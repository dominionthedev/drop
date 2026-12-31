.PHONY: build tidy test fmt check check-rust unicode

build:
	go build ./...

tidy:
	go mod tidy

test:
	go test ./... -race

fmt:
	gofmt -w .

check:
	./scripts/check.sh

check-rust:
	./scripts/check-rust.sh

# The Rust version's Unicode table, from the data the Go version uses.
unicode:
	go run ./internal/unicodegen > rust/src/unicode/table.rs
