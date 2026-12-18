.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara2019 demo
serve: build
	./bin/ara2019 serve
grafico: build
	./bin/ara2019 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara2019 grafico /tmp/ara2019-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2019-grafico-check.svg
	./bin/ara2019 demo > /dev/null
	./bin/ara2019 lab exemplo/items.json > /dev/null
clean:
	cargo clean
