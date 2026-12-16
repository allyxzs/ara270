# ARA 270 — Mulheres em Rede
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara270 demo

serve: build
	./bin/ara270 serve

grafico: build
	./bin/ara270 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara270 grafico /tmp/ara270-grafico-check.svg
	diff assets/grafico.svg /tmp/ara270-grafico-check.svg
	./bin/ara270 demo > /dev/null
	./bin/ara270 analisar exemplo/rede.json > /dev/null

clean:
	cargo clean
