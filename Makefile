.PHONY: help fmt docs lint precommit security install-audit

help:
	@echo "Targets:"
	@echo "  make fmt         - Run rustfmt"
	@echo "  make docs        - Generate Rust docs"
	@echo "  make lint        - Run Rust + shell lint checks"
	@echo "  make precommit   - Run local pre-commit checks"
	@echo "  make security    - Run cargo-audit (if installed)"
	@echo "  make install-audit - Install cargo-audit"

fmt:
	cargo fmt --all

docs:
	./scripts/generate-docs.sh

lint:
	cargo fmt --all -- --check
	cargo clippy --all-targets --all-features -- -D warnings
	@if find scripts -type f -name "*.sh" | grep -q .; then \
		if command -v shellcheck >/dev/null 2>&1; then \
			find scripts -type f -name "*.sh" -print0 | xargs -0 shellcheck; \
		else \
			echo "shellcheck not found, skipping shellcheck"; \
		fi; \
		if command -v shfmt >/dev/null 2>&1; then \
			find scripts -type f -name "*.sh" -print0 | xargs -0 shfmt -d; \
		else \
			echo "shfmt not found, skipping shfmt check"; \
		fi; \
	fi

precommit:
	./scripts/precommit-checks.sh

security:
	@if command -v cargo-audit >/dev/null 2>&1; then \
		cargo audit; \
	else \
		echo "cargo-audit not found. Run: make install-audit"; \
		exit 1; \
	fi

install-audit:
	cargo install cargo-audit
