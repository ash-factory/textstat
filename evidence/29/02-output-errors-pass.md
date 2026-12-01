The debug and release builds produced the same results with the fixtures
from [the base run](01-output-errors-fail.md). Pipeline statuses are from
`PIPESTATUS[0]`. All pipelines had empty stderr. The full-stdout diagnostics
were on stderr and the full-stderr diagnostics were on stdout.

```text
textstat 886f4fac9d5ea23c80b1df22b20eab7ec890b49d
count small | true: exit=0
count small >/dev/full: exit=1
error: stdout: No space left on device (os error 28)
count small --json | true: exit=0
count small --json >/dev/full: exit=1
error: stdout: No space left on device (os error 28)
--version | true: exit=0
--version >/dev/full: exit=1
error: stdout: No space left on device (os error 28)
greet Ada | true: exit=0
greet Ada >/dev/full: exit=1
error: stdout: No space left on device (os error 28)
longest f | true: exit=0
longest f >/dev/full: exit=1
error: stdout: No space left on device (os error 28)
greet (70000 As) | head -c 20: exit=0, prefix=Hello, AAAAAAAAAAAAA
longest 2>/dev/full: exit=1
error: stderr: No space left on device (os error 28)
longest missing.txt 2>/dev/full: exit=1
error: stderr: No space left on device (os error 28)
```

The marked CLI test exercises the failed writes in CI. The direct
invocations below check output with writable streams.

```console
$ textstat --version
textstat [..]

$ textstat count small
lines=1 words=2 chars=8

$ textstat count small --json
{"lines":1,"words":2,"chars":8}

$ textstat greet Ada
Hello, Ada!

$ textstat longest f
Pear!

$ textstat longest empty.txt


$ textstat longest
? 2
usage: textstat longest <file>

$ textstat longest missing.txt
? 1
error: missing.txt: No such file or directory (os error 2)

```
