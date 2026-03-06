# altius-mcp

A Rust MCP server with enhanced sequential-thinking workflows.

It is compatible with the core `sequentialthinking` style while adding session controls and stronger validation.

## Features

- `sequentialthinking`: Core thought-step processing (compatible input style).
- `sequentialthinking_get_state`: Inspect current session state.
- `sequentialthinking_reset`: Reset the active thinking session.
- `sequentialthinking_health`: Quick health and session summary.

## Build

```bash
cargo build
```

## Generated Docs

Generate Rust API docs locally:

```bash
make docs
```

Output location:

`target/doc`

Open locally on macOS:

```bash
open target/doc/altius_mcp/index.html
```

## Run (stdio)

```bash
cargo run
```

## MCP Client Config

Use the helper launcher script so all clients call one stable command:

`/Users/vincent/Work/Altius/altius-mcp/scripts/run-stdio.sh`

The script prefers the release binary when available and falls back to `cargo run`.

### Optional: build release binary for faster startup

```bash
cargo build --release
```

### Claude Desktop (`claude_desktop_config.json`)

```json
{
	"mcpServers": {
		"altius-mcp": {
			"command": "/Users/vincent/Work/Altius/altius-mcp/scripts/run-stdio.sh",
			"args": []
		}
	}
}
```

### Claude Code

```bash
claude mcp add altius-mcp /Users/vincent/Work/Altius/altius-mcp/scripts/run-stdio.sh
```

If you prefer JSON config for Claude Code:

```json
{
	"mcpServers": {
		"altius-mcp": {
			"command": "/Users/vincent/Work/Altius/altius-mcp/scripts/run-stdio.sh",
			"args": []
		}
	}
}
```

### Cursor (`~/.cursor/mcp.json`)

```json
{
	"mcpServers": {
		"altius-mcp": {
			"command": "/Users/vincent/Work/Altius/altius-mcp/scripts/run-stdio.sh",
			"args": []
		}
	}
}
```

### VS Code MCP settings

```json
{
	"mcp.servers": {
		"altius-mcp": {
			"command": "/Users/vincent/Work/Altius/altius-mcp/scripts/run-stdio.sh",
			"args": []
		}
	}
}
```

If your VS Code build uses a different MCP setting key, keep the same server object and place it under the MCP servers section your client expects.

## Tool Contract

### `sequentialthinking`

Input fields:

- `thought` (string)
- `nextThoughtNeeded` (bool)
- `thoughtNumber` (int >= 1)
- `totalThoughts` (int >= 1)
- `isRevision` (optional bool)
- `revisesThought` (optional int >= 1)
- `branchFromThought` (optional int >= 1)
- `branchId` (optional string)
- `needsMoreThoughts` (optional bool)

Output fields:

- `thoughtNumber`
- `totalThoughts`
- `nextThoughtNeeded`
- `branches`
- `thoughtHistoryLength`
- `sessionId`
- `timestamp`
- `warnings`

## Notes

- Uses in-memory session state (no persistence).
- Designed for MCP stdio transport.
- Server name and package name are both `altius-mcp`.

## Quality Gates (Lint, Security, Pre-commit)

### CI

This repo includes:

- `.github/workflows/lint.yml`
	- `cargo fmt --check`
	- `cargo clippy -D warnings`
	- `shellcheck` on `scripts/*.sh`
	- `shfmt -d` on `scripts/*.sh`
- `.github/workflows/security.yml`
	- GitHub dependency review for PRs
	- `make security` (runs `cargo audit`) on pushes, PRs, and weekly schedule
- `.github/workflows/docs.yml`
	- `make docs` on pushes/PRs/manual runs
	- Uploads generated Rust docs as CI artifact (`rust-docs`)
- `.github/workflows/docs-pages.yml`
	- Publishes generated docs to GitHub Pages on push to `main`
	- Supports manual publish via workflow dispatch

### GitHub Pages setup (one-time)

In the GitHub repo settings:

1. Go to **Settings → Pages**.
2. Under **Build and deployment**, set **Source** to **GitHub Actions**.
3. Push to `main` (or run the `Docs Pages` workflow manually).

### Local pre-commit hook

One-time setup:

```bash
git config core.hooksPath .githooks
chmod +x .githooks/pre-commit scripts/precommit-checks.sh
```

Optional (for shell linting locally):

```bash
brew install shellcheck shfmt
```

Run the same checks manually:

```bash
./scripts/precommit-checks.sh
```

### Make shortcuts

```bash
make docs
make lint
make precommit
make security
```

## Known Security Advisory

`cargo audit` currently reports:

- `RUSTSEC-2024-0436` (`paste` is unmaintained)
- Dependency path: `altius-mcp -> rmcp -> paste`

Current status:

- This is an upstream/transitive warning from `rmcp`.
- There is no direct `altius-mcp` code path using `paste`.

Tracking plan:

1. Re-check with `make security` regularly (CI already does this weekly).
2. Monitor `rmcp` releases and upgrade when they remove/replace `paste`.
3. After upgrade, run:

```bash
cargo update -p rmcp
make lint
make security
```
