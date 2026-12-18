.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo:
	./bin/ara2011 demo
grafico:
	./bin/ara2011 grafico assets/grafico.svg
serve:
	./bin/ara2011 serve
assets:
	python3 tools/make_assets.py
check: test
	./bin/ara2011 grafico /tmp/ara2011-grafico-check.svg
	diff assets/grafico.svg /tmp/ara2011-grafico-check.svg
	./bin/ara2011 demo > /dev/null
	./bin/ara2011 survey exemplo/cenario.json > /dev/null
clean:
	rm -rf target __pycache__ tools/__pycache__ bin/.ara2011-bin
