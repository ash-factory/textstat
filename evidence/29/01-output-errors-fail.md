The release build reported
`textstat 01e5ccc532d4bc13113cfcf9debc152c691f9cfe`. In a temporary directory,
`small` contained `one two` followed by LF and `f` contained `猫猫猫 Pear! fig`.
Pipeline statuses are from `PIPESTATUS[0]`.

| Invocation | textstat exit | Observed output |
|---|---|---|
| `count small \| true` | 101 | stdout broken-pipe panic on stderr |
| `count small --json \| true` | 0 | Empty stderr |
| `--version \| true` | 101 | stdout broken-pipe panic on stderr |
| `greet Ada \| true` | 0 | Empty stderr |
| `longest f \| true` | 0 | Empty stderr |
| `count small >/dev/full` | 101 | stdout write panic on stderr |
| `count small --json >/dev/full` | 101 | stdout write panic on stderr |
| `--version >/dev/full` | 101 | stdout write panic on stderr |
| `greet Ada >/dev/full` | 101 | stdout write panic on stderr |
| `longest f >/dev/full` | 1 | `error: stdout: No space left on device (os error 28)` on stderr |
| `greet` with 70,000 As, piped to `head -c 20` | 101 | `Hello, AAAAAAAAAAAAA` from head and stdout broken-pipe panic on stderr |
| `longest 2>/dev/full` | 101 | Empty stdout |
| `longest missing.txt 2>/dev/full` | 101 | Empty stdout |

The short writes can finish before `true` closes its pipe. The exit-101
pipeline runs reported `failed printing to stdout: Broken pipe (os error 32)`.
The stdout write panics on `/dev/full` reported
`failed printing to stdout: No space left on device (os error 28)`.
