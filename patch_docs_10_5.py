import os

# Update README.md
readme = "README.md"
if os.path.exists(readme):
    with open(readme, "r") as f:
        content = f.read()
    
    if "GOAT_MIGRATION_GUIDE.md" not in content:
        link_str = "\n- [GOAT Migration Guide](docs/GOAT_MIGRATION_GUIDE.md) - Coming from Claude Code, Aider, or Cursor?"
        target = "- [GOAT Alpha Quickstart]"
        idx = content.find(target)
        if idx != -1:
            end_idx = content.find("\n", idx)
            content = content[:end_idx+1] + link_str[1:] + "\n" + content[end_idx+1:]
            with open(readme, "w") as f:
                f.write(content)

# Update GOAT_ALPHA_QUICKSTART.md
quick = "docs/GOAT_ALPHA_QUICKSTART.md"
if os.path.exists(quick):
    with open(quick, "r") as f:
        content = f.read()
    
    if "GOAT_MIGRATION_GUIDE.md" not in content:
        content += "\n## Migrating from other tools?\nCheck out the [Migration Guide](GOAT_MIGRATION_GUIDE.md).\n"
        with open(quick, "w") as f:
            f.write(content)

print("Docs updated.")
