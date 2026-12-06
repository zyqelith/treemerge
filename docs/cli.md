# Command-Line Reference

## Global usage

```text
treemerge <COMMAND>
```

Global options:

| Option | Meaning |
| --- | --- |
| `-h`, `--help` | Display command help. |
| `-V`, `--version` | Display the package version. |

## `treemerge merge`

```text
treemerge merge <BASE_PATH> <OURS_PATH> <THEIRS_PATH> [--path <ORIGINAL_PATH>]
```

Performs a three-way merge and writes the result to `OURS_PATH`.

| Argument | Git placeholder | Purpose |
| --- | --- | --- |
| `BASE_PATH` | `%O` | Common ancestor temporary file. |
| `OURS_PATH` | `%A` | Current version and merge output. |
| `THEIRS_PATH` | `%B` | Other version temporary file. |
| `--path` | `%P` | Original repository path used for language detection. |

Direct invocation normally infers the language from `OURS_PATH`. Git temporary
files often have no extension, so the installed driver always supplies `--path`.

### Exit codes

| Code | Meaning | Recommended action |
| --- | --- | --- |
| `0` | Clean merge | Inspect the diff and run project tests. |
| `1` | Merge conflicts | Resolve markers, test, and stage the result. |
| `2` | Operational error | Read stderr; do not accept an incomplete merge. |

### Examples

```sh
treemerge merge base.py ours.py theirs.py
```

```sh
treemerge merge /tmp/base /tmp/ours /tmp/theirs --path src/example.ts
```

PowerShell status check:

```powershell
treemerge merge base.py ours.py theirs.py
$LASTEXITCODE
```

## `treemerge install`

```text
treemerge install
```

Must run at a Git work-tree root. Writes repository-local merge configuration
and updates `.gitattributes`. It does not modify global Git configuration.

The command is idempotent: repeated runs replace the managed block rather than
duplicating it.

## `treemerge uninstall`

```text
treemerge uninstall
```

Removes treemerge's repository-local configuration and managed attributes block.
Missing configuration keys are treated as already removed. Other Git or file
errors are reported.

## Error handling

Errors are printed to standard error with the `treemerge:` prefix. Conflict
messages use the same stream. Scripts must check the numeric exit status rather
than parsing human-readable output.

## Automation notes

- Never ignore exit code `2` and commit OURS blindly.
- Back up important uncommitted work before testing merge tools.
- Use temporary repositories for CI or integration testing.
- Do not pass untrusted shell strings as a constructed command; invoke the
  executable with an argument array.
- treemerge does not provide a daemon, network API, or watch mode.
