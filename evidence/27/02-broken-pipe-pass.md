Both the debug and release builds identified themselves as
`textstat ec44bd80448f1b1e5e2d75433cf2711a2a80cb39`. The two pipe cases used
the same inputs and setup as [the base run](01-broken-pipe-fail.md).

```text
longest long.txt | head -c 20: textstat exit=0, head stdout=b'xxxxxxxxxxxxxxxxxxxx'
textstat stderr=b''
longest f with pipe reader closed before launch: textstat exit=0
textstat stderr=b''
```

Redirecting the release build's stdout to `/dev/full` also exercised the write
error path.

```text
error: stdout: No space left on device (os error 28)
full device exit=1
```

The marked Rust test exercises the pipe cases in CI. Trycmd runs the direct CLI
invocations below.

```console
$ textstat --version
textstat [..]

$ textstat longest f
Pear!

$ textstat longest empty.txt


$ textstat longest missing.txt
? 1
error: missing.txt: No such file or directory (os error 2)

```
