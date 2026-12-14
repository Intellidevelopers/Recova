# Workspace

cli parses commands, loads display preferences and dispatches menu selections. tui owns keyboard menus and terminal prompts. core connects shared operations to mnemonic, wallet and chains. crypto wraps the primitive libraries. security owns read limits, hidden input and sanitized errors. jobs enforces bounded search and observes cancellation. report writes public operation results to the selected output. First-party crates inherit the workspace unsafe-code prohibition.
