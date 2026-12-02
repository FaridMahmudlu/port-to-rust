build: $(shell find src/main -name '*.java')
	rm -rf build && javac -d build $^ && touch build
test: build
	javac -d build-test -cp build $(shell find src/test -name '*.java') && java -ea -cp build:build-test com.example.ledger.LedgerTest
clean:
	rm -rf build build-test
.PHONY: test clean
