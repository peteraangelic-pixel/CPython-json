.PHONY: scanner-module
scanner-module:
	$(CC) $(MODULE__JSON_CFLAGS) $(PY_STDMODULE_CFLAGS) $(CCSHARED) $(SCANNER_FLAGS) -I"$(srcdir)/Modules" -fopt-info-vec-optimized -c "$(SCANNER_SOURCE)" -o "$(SCANNER_OUTPUT)/_json.o"
	$(BLDSHARED) "$(SCANNER_OUTPUT)/_json.o" $(MODULE__JSON_LDFLAGS) $(MODULE_LDFLAGS_SHARED) -o "$(SCANNER_OUTPUT)/_json$(EXT_SUFFIX)"
