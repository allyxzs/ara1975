.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara1975 demo
grafico:
	./bin/ara1975 grafico assets/grafico.svg
serve:
	./bin/ara1975 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara1975 grafico /tmp/ara1975-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1975-grafico-check.svg
	./bin/ara1975 demo > /dev/null
	./bin/ara1975 log exemplo/find.json > /dev/null
clean:
	cargo clean
