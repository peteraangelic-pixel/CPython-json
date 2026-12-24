#define _GNU_SOURCE
#include <inttypes.h>
#include <link.h>
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>

static uintptr_t address;
static uint64_t vaddr;
static size_t bin_count;
static unsigned short *bins;

static int find_text(struct dl_phdr_info *image, size_t size, void *data) {
    (void)size;
    (void)data;
    if (*image->dlpi_name) {
        return 0;
    }
    for (unsigned i = 0; i < image->dlpi_phnum; i++) {
        const ElfW(Phdr) *header = &image->dlpi_phdr[i];
        if (header->p_type == PT_LOAD && (header->p_flags & PF_X)) {
            vaddr = header->p_vaddr;
            address = image->dlpi_addr + vaddr;
            bin_count = (header->p_memsz + 1) / 2;
            return 1;
        }
    }
    return 0;
}

static void save_samples(void) {
    if (!bins) {
        return;
    }
    unsigned short unused = 0;
    profil(&unused, 0, 0, 0);
    FILE *output = fopen(getenv("CORE_PROFILE_OUT"), "wb");
    if (!output ||
        fwrite(&vaddr, sizeof(vaddr), 1, output) != 1 ||
        fwrite(bins, sizeof(*bins), bin_count, output) != bin_count ||
        fclose(output) != 0) {
        perror("save samples");
        _exit(1);
    }
    free(bins);
}

__attribute__((constructor))
static void start_sampling(void) {
    if (!getenv("CORE_PROFILE_OUT")) {
        return;
    }
    if (!dl_iterate_phdr(find_text, NULL)) {
        fputs("No executable text segment\n", stderr);
        _exit(1);
    }
    bins = calloc(bin_count, sizeof(*bins));
    if (!bins || profil(bins, bin_count * sizeof(*bins), address, 65536) != 0 ||
        atexit(save_samples) != 0) {
        perror("start sampling");
        _exit(1);
    }
}
