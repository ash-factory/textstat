```console
$ textstat --version
textstat [..]

$ textstat longest unicode.txt
Pear!

$ textstat longest tie.txt
plum

$ textstat longest empty.txt


$ textstat longest whitespace.txt


$ textstat count count.txt
lines=1 words=2 chars=8

$ textstat count count.txt --json
{"lines":1,"words":2,"chars":8}

$ textstat longest
? 2
usage: textstat longest <file>

$ textstat longest missing.txt
? 1
error: missing.txt: No such file or directory (os error 2)

```
