# `engine_assets`

Loads and validates the initial editable project manifest. Source files are
version-controlled TOML with stable IDs; source paths are locations, not
identity. Future cooking can turn validated source definitions into generated
runtime data without replacing the source files as the editing authority.

The implemented manifest has `schema_version`, a stable project `id`, a
human-readable `name`, and optional `[[assets]]` entries with stable `id`,
`kind`, and `source`. Version 1 IDs use lowercase dot-separated segments.
Duplicate asset IDs within one project are rejected. References, file
existence, and domain-specific asset validation are not implemented yet.

See [`examples/minimal-project/project.toml`](../../examples/minimal-project/project.toml).
