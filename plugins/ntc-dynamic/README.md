# ntc-dynamic

A small example plugin with `completion = "dynamic"`. It has no dependencies;
build it with the Rust compiler that ships with the ntc toolchain:

```text
rustc --edition=2021 src/main.rs -o ntc-dynamic.exe
```

Install and trust it in an isolated shell checkout:

```text
ntc plugin install ./plugins/ntc-dynamic
ntc plugin trust com.ntc.dynamic
```

Try `dyncomp <TAB>`. The manifest's static hints appear immediately. Type
`dyncomp https://exa` and pause; the host refreshes the completion cache in the
background, so the next completion (`<TAB>` again, or after another keystroke)
offers `https://example.com` and `https://example.org`.

`command/run` is included too:

```text
dyncomp hello
```

The plugin is intentionally minimal: it reads the few JSON string fields it
needs and returns candidates without any side effects. A real plugin should use
a JSON library and validate every request field.
