.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1339 demo
serve: build
	./bin/ara1339 serve
grafico: build
	./bin/ara1339 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1339 grafico /tmp/ara1339-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1339-grafico-check.svg
	./bin/ara1339 demo > /dev/null
	./bin/ara1339 studio exemplo/projeto.json > /dev/null
clean:
	cargo clean
