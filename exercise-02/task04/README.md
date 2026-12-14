# Umgebungsvariablen und Eingabeparameter

Bevor Sie mit der Bearbeitung beginnen, lesen Sie sich die folgenden beiden Dokumentationen der Rust-STD durch:
- [env::args](https://doc.rust-lang.org/std/env/fn.args.html)
- [env::var](https://doc.rust-lang.org/std/env/fn.var.html)

## A) `env.args()`

Erweitern Sie das Programm in `env_args.rs` an den entsprechenden Stellen um die fehlenden Aufrufe.
Führen Sie das Programm mit unterschiedlichen Eingabeparametern aus.

Passen Sie Ihre Implementation an und testen Sie unterschiedlichen Schleifentypen für den zweiten Teil. \
Welche funktioniert am besten?

```bash
./binary arg1 arg2 "Long Arg as string literal" arg4
```


## B) `env.var()`

Erweitern Sie das Programm in `env_var.rs` so, dass die vordefinierte Variable `RUST_INPUT` gelesen wird. \
Verarbeiten Sie die Variable korrekt und geben Sie den Inhalt aus.

So können Sie Umgebungsvariablen definieren:
```bash
RUST_INPUT="My Variable Content" ./binary

export RUST_INPUT="My Variable Content"
./binary
```