.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara795 demo

grafico: build
	./bin/ara795 grafico assets/grafico.svg

serve: build
	./bin/ara795 serve

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara795 grafico /tmp/ara795-grafico-check.svg
	diff assets/grafico.svg /tmp/ara795-grafico-check.svg
	./bin/ara795 demo > /dev/null

clean:
	cargo clean
