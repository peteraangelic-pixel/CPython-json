// Benchmark full-document parsing and a common two-field projection in NDJSON.
#include "yyjson.h"
#include "simdjson.h"

#include <algorithm>
#include <array>
#include <chrono>
#include <cstddef>
#include <cstdint>
#include <cstring>
#include <fstream>
#include <iostream>
#include <iterator>
#include <memory>
#include <stdexcept>
#include <string>
#include <string_view>
#include <vector>

namespace {
using Clock = std::chrono::steady_clock;
using Row = std::array<uint64_t, 2>;

// One document owns this scratch space at a time. Reset only after all of its
// values have been consumed. If an unusually large document exhausts it, the
// caller retries with the library's default allocator.
struct Scratch {
    alignas(std::max_align_t) std::array<unsigned char, 65'536> buffer;
    size_t used = 0;

    static void *allocate(void *ctx, size_t size) {
        auto &arena = *static_cast<Scratch *>(ctx);
        constexpr size_t alignment = alignof(std::max_align_t);
        const size_t start = (arena.used + alignment - 1) & ~(alignment - 1);
        if (start > arena.buffer.size() || size > arena.buffer.size() - start) {
            return nullptr;
        }
        arena.used = start + size;
        return arena.buffer.data() + start;
    }

    static void *resize(void *ctx, void *ptr, size_t old_size, size_t new_size) {
        auto &arena = *static_cast<Scratch *>(ctx);
        if (!ptr) {
            return allocate(ctx, new_size);
        }
        auto *bytes = static_cast<unsigned char *>(ptr);
        const size_t offset = static_cast<size_t>(bytes - arena.buffer.data());
        if (old_size == arena.used - offset && new_size <= arena.buffer.size() - offset) {
            arena.used = offset + new_size;
            return ptr;
        }
        void *other = allocate(ctx, new_size);
        if (other) {
            std::memcpy(other, ptr, std::min(old_size, new_size));
        }
        return other;
    }

    static void release(void *, void *) {}

    yyjson_alc allocator() { return {allocate, resize, release, this}; }
};

std::vector<std::string_view> lines_in(std::string_view input) {
    std::vector<std::string_view> lines;
    while (!input.empty()) {
        const size_t end = input.find('\n');
        const std::string_view line = input.substr(0, end);
        if (line.find_first_not_of(" \t\r") != std::string_view::npos) {
            lines.push_back(line);
        }
        if (end == std::string_view::npos) {
            break;
        }
        input.remove_prefix(end + 1);
    }
    return lines;
}

yyjson_doc *read_yy(std::string_view line, Scratch *scratch, size_t &fallbacks,
                   const yyjson_alc *pool = nullptr) {
    yyjson_read_err error;
    auto *input = const_cast<char *>(line.data()); // Non-insitu mode leaves input intact.
    yyjson_alc allocator;
    if (scratch) {
        scratch->used = 0;
        allocator = scratch->allocator();
        pool = &allocator;
    }
    if (pool) {
        auto *doc = yyjson_read_opts(input, line.size(), 0, pool, &error);
        if (doc || error.code != YYJSON_READ_ERROR_MEMORY_ALLOCATION) {
            return doc;
        }
        ++fallbacks;
    }
    return yyjson_read_opts(input, line.size(), 0, nullptr, &error);
}

Row yy_row(yyjson_doc *doc) {
    yyjson_val *root = yyjson_doc_get_root(doc);
    yyjson_val *id = yyjson_obj_get(root, "id");
    yyjson_val *count = yyjson_obj_get(root, "retweet_count");
    if (!yyjson_is_uint(id) || !yyjson_is_uint(count)) {
        throw std::runtime_error("expected unsigned id and retweet_count");
    }
    return {yyjson_get_uint(id), yyjson_get_uint(count)};
}

template <typename Visit>
size_t run_yy(const std::vector<std::string_view> &lines, Scratch *scratch,
              const yyjson_alc *pool, Visit visit) {
    size_t fallbacks = 0;
    for (auto line : lines) {
        std::unique_ptr<yyjson_doc, decltype(&yyjson_doc_free)> doc(
            read_yy(line, scratch, fallbacks, pool), yyjson_doc_free);
        if (!doc) {
            throw std::runtime_error("invalid NDJSON record");
        }
        visit(yy_row(doc.get()));
    }
    return fallbacks;
}

template <typename Visit>
void run_simd(const std::vector<std::string_view> &lines, simdjson::dom::parser &parser,
              Visit visit) {
    for (auto line : lines) {
        // All views point into the same allocation with SIMDJSON_PADDING
        // trailing bytes, so each view can be parsed without a padding copy.
        simdjson::dom::element record = parser.parse(line.data(), line.size(), false);
        visit({record["id"].get_uint64().value(), record["retweet_count"].get_uint64().value()});
    }
}

void test_scratch() {
    Scratch scratch;
    size_t fallbacks = 0;
    const std::string large = "{\"id\":1,\"retweet_count\":2,\"text\":\"" +
                              std::string(scratch.buffer.size() * 2, 'x') + "\"}";
    auto *doc = read_yy(large, &scratch, fallbacks);
    if (!doc || fallbacks != 1 || yy_row(doc) != Row{1, 2}) {
        throw std::runtime_error("scratch exhaustion did not fall back correctly");
    }
    yyjson_doc_free(doc);
    for (auto invalid : {"{", "[1,]", "{\"x\":\"\\q\"}"}) {
        doc = read_yy(invalid, &scratch, fallbacks);
        if (doc) {
            yyjson_doc_free(doc);
            throw std::runtime_error("invalid input accepted");
        }
    }
}

void bench(std::istream &file, int rounds) {
    const std::string input((std::istreambuf_iterator<char>(file)), {});
    const simdjson::padded_string padded(input);
    const auto lines = lines_in(std::string_view(padded.data(), padded.size()));
    if (lines.empty()) {
        throw std::runtime_error("no NDJSON records");
    }
    Scratch scratch;
    Scratch pool_memory;
    yyjson_alc pool;
    if (!yyjson_alc_pool_init(&pool, pool_memory.buffer.data(), pool_memory.buffer.size())) {
        throw std::runtime_error("unable to initialize yyjson pool");
    }
    simdjson::dom::parser parser;
    std::vector<Row> expected;
    for (auto line : lines) {
        size_t fallbacks = 0;
        std::unique_ptr<yyjson_doc, decltype(&yyjson_doc_free)> base(
            read_yy(line, nullptr, fallbacks), yyjson_doc_free);
        std::unique_ptr<yyjson_doc, decltype(&yyjson_doc_free)> candidate(
            read_yy(line, &scratch, fallbacks), yyjson_doc_free);
        std::unique_ptr<yyjson_doc, decltype(&yyjson_doc_free)> pooled(
            read_yy(line, nullptr, fallbacks, &pool), yyjson_doc_free);
        if (!base || !candidate || !pooled ||
            !yyjson_equals(yyjson_doc_get_root(base.get()), yyjson_doc_get_root(candidate.get())) ||
            !yyjson_equals(yyjson_doc_get_root(base.get()), yyjson_doc_get_root(pooled.get()))) {
            throw std::runtime_error("yyjson document mismatch");
        }
        expected.push_back(yy_row(base.get()));
    }
    size_t offset = 0;
    run_simd(lines, parser, [&](Row row) {
        if (row != expected.at(offset++)) {
            throw std::runtime_error("projection mismatch against simdjson");
        }
    });
    if (offset != expected.size()) {
        throw std::runtime_error("simdjson row count mismatch");
    }
    Row totals{};
    for (Row row : expected) {
        totals[0] += row[0];
        totals[1] += row[1];
    }
    constexpr std::array names = {"yyjson", "yyjson_scratch", "simdjson_dom", "yyjson_pool"};
    constexpr int orders[][4] = {{0, 1, 3, 2}, {1, 2, 0, 3}, {2, 3, 1, 0}, {3, 0, 2, 1}};
    std::cout << "round,engine,rows,seconds,ns_per_row,fallbacks\n";
    for (int round = -1; round < rounds; ++round) {
        for (int engine : orders[std::max(round, 0) % 4]) {
            Row sum{};
            size_t fallbacks = 0;
            unsigned passes = 0;
            auto visit = [&](Row row) { sum[0] += row[0]; sum[1] += row[1]; };
            auto started = Clock::now();
            double elapsed;
            do {
                if (engine == 2) {
                    run_simd(lines, parser, visit);
                } else {
                    fallbacks += run_yy(lines, engine == 1 ? &scratch : nullptr,
                                        engine == 3 ? &pool : nullptr, visit);
                }
                ++passes;
                elapsed = std::chrono::duration<double>(Clock::now() - started).count();
            } while (elapsed < 0.13);
            if (sum != Row{totals[0] * passes, totals[1] * passes}) {
                throw std::runtime_error("timed projection mismatch");
            }
            if (round >= 0) {
                const size_t rows = lines.size() * passes;
                std::cout << round << ',' << names[engine] << ',' << rows << ',' << elapsed
                          << ',' << elapsed * 1e9 / rows << ',' << fallbacks << '\n';
            }
        }
    }
}
} // namespace

int main(int argc, char **argv) {
    try {
        test_scratch();
        if (argc == 2 && std::string_view(argv[1]) == "--self-test") {
            return 0;
        }
        if (argc != 2) {
            throw std::runtime_error("usage: ndjson_bench FILE.ndjson | --self-test");
        }
        std::ifstream file(argv[1], std::ios::binary);
        if (!file) {
            throw std::runtime_error("unable to open input file");
        }
        bench(file, 12);
    } catch (const std::exception &error) {
        std::cerr << error.what() << '\n';
        return 1;
    }
}
