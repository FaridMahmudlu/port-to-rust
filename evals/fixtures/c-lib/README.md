# Fixture: c-lib

Tiny C CLI used to evaluate the skill. Traps: manual memory (`calloc`/`realloc`/`free`),
`strtok` merging adjacent delimiters, `atoi` leniency, header/source pairs, usage exit code 2.

Build: `make` → `./tok "a,,b" ","`
