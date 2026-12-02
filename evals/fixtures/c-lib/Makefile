CFLAGS ?= -O2 -Wall -Wextra
tok: src/main.c src/tok.c src/buf.c
	$(CC) $(CFLAGS) -o $@ $^
clean:
	rm -f tok
