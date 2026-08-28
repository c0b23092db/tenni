# Tenni（てんい）
日本語: [README-ja.md](./README/README-ja.md)

```bash
tnn
```

**A file-moving tool that moves files based on Glob and Regex patterns.**

## ⭐ Features ⭐

- **Three matching modes**: `glob`, `regex`, and `normal`.
- **Custom rule names**: Name rules freely, such as `[bookmarks]` or `[markdown]`.
- **Process multiple rules at once**: Define multiple file-moving rules in TOML configuration files.
- **Dry-run support**: Preview operations before moving files.
- **Multiple TOML configuration files**: Customize behavior with multiple configuration files.

## 💻 Supported Environments 💻

### OS

#### Tested

- [x] Windows 11

#### Not tested

- [ ] Linux
- [ ] macOS

## 📦 Installation 📦

### Cargo

#### Install from crates.io

```bash
cargo install tenni
```

#### Install from Git

```bash
cargo install --git https://github.com/c0b23092db/tenni
```

## 📖 Commands 📖

```
> tnn help
CLI: Move Files based on patterns

Usage: tnn.exe [OPTIONS] [COMMAND]

Commands:
  ls     Show Register Rule
  move   Move files along the rule
  match  Show files that match the pattern
  help   Print this message or the help of the given subcommand(s)

Options:
      --config <path>  Config File Path
  -h, --help           Print help
  -V, --version        Print version
```

### Subcommands

#### `ls`

```bash
tnn ls
```

Show the available rules.

```bash
tnn ls [arguments]...
```

Show detailed information about the rules specified by the arguments.

#### `move`

```bash
tnn
tnn move
```

Move files according to the rules defined in the configuration files.

```bash
tnn move [arguments]...
```

Move files using only the rules specified by the arguments.

#### `match`

```bash
tnn match
```

Show files that match the rules defined in the configuration files.

```bash
tnn match [arguments]...
```

Show files that match only the rules specified by the arguments.

#### `help`

```bash
tnn help
```

Show command help.

### Hidden Options

#### `colon-sharp-question`

```bash
tnn --colon-sharp-question
```

Display the loaded configuration in `"{:#?}"` format.

### Options

#### `--config`

```bash
tnn --config <path>
```

Specify the configuration file to load.

#### `--help`

```bash
tnn --help
tnn <command> --help
```

Show command help.

#### `--version`

```bash
tnn --version
```

Show the application version.

## ⚙ Configuration File ⚙

### Important

- Configuration files are loaded in the following priority order: the file specified with `--config`, `./tenni.toml`, and TOML files in `~/.config/tenni`.

### Example

```toml
[markdown]
match_mode = "glob"
from = "~/Downloads"
to = "~/Documents/Obsidian/Inbox"
pattern = ["*.md"]
```

This example defines a rule that moves files with the `.md` extension from `~/Downloads` to `~/Documents/Obsidian/Inbox`.

### Configuration Items

#### **General**

##### `no_global`

When set to `true`, the configuration file is excluded from global configuration loading.

The highest-priority configuration file is always loaded.

#### **Rule**

##### `match_mode`

Select the matching mode:

- `normal`: Treat the value as a path without pattern matching.
- `glob`: Treat the value as a Glob pattern.
- `regex`: Treat the value as a Regex pattern.

##### `from`

Specify the source file or directory.

##### `to`

Specify the destination file or directory.

##### `pattern`

Specify the file name or extension patterns to match.

## 🕹️ Usage Examples 🕹️

```bash
# Show matching files
tnn match

# Move files
tnn move

# Run only specific rules
tnn move markdown pictures

# Show the list of rules
tnn ls
```

## 🔌 Debugging 🔌

- To stop loading a global configuration file, set `no_global = true`.

## 📜 License 📜

[MIT License](./LICENSE) / [http://www.opensource.org/licenses/MIT](http://www.opensource.org/licenses/MIT)
