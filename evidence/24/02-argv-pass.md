The same file with a literal FF byte in its name was used on the fixed build.
Trycmd parses transcript arguments as UTF-8 strings. The marked Rust CLI test
passes the raw filename during CI, and the console block replays the UTF-8 cases.

Observed on both the debug and release builds, in Python byte-string notation:

```text
[b'longest', b'bad\xff.txt'] -> exit 2, stdout b'', stderr b'error: arguments must be valid UTF-8\n'
[b'count', b'bad\xff.txt'] -> exit 2, stdout b'', stderr b'error: arguments must be valid UTF-8\n'
```

```console
$ textstat --version
textstat [..]

$ textstat longest sample.txt
worldish

$ textstat longest empty.txt


$ textstat longest
? 2
usage: textstat longest <file>

```
