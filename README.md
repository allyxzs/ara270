# ARA 270 · Mulheres em Rede

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo do ARA 270">

> **Apoio, carreira e segurança entre mulheres — a rede organizada, sem sair da sua máquina.**

O Mulheres em Rede reúne os três pilares de uma rede de mulheres num painel
só: os **círculos de apoio** (quem se encontra, com que presença), as **metas
de carreira** (progresso, prazo e próximo passo) e um **checklist de
segurança** prático — com alertas quando um círculo esfria, uma meta aperta
ou um item de segurança fica pendente. Tudo **local e privado**, só em
`127.0.0.1:2700`: nenhum nome, meta ou item de segurança sai do computador.

## O que ele faz

- **Círculos de apoio** com anel de presença, participantes e encontros/mês.
- **Metas de carreira** ordenadas por prazo, com próximo passo explícito e
  alerta para meta vencendo em até 30 dias com menos de 50%.
- **Checklist de segurança** por categoria (rede, documentos, digital,
  finanças), com pendências destacadas.
- **Índice da rede** transparente: apoio 40% + carreira 35% + segurança 25%.
- Segredos colados por engano em campos livres são **mascarados** na saída.

## ⚠️ Ressalva honesta

Este agente só **organiza informações** na sua máquina. Ele **não substitui**
sua rede de apoio, atendimento especializado (jurídico, psicológico ou de
saúde) nem serviços de emergência. Em risco imediato, ligue **190**; para
orientação e denúncia de violência contra a mulher no Brasil, o **Ligue 180**
é gratuito e sigiloso. A mesma ressalva aparece na página, no relatório e na API.

## Demo (saída real, dados fictícios)

```text
ARA 270 · Mulheres em Rede — apoio, carreira e segurança entre mulheres
Referência: 2026-12-16 (demo offline, dados fictícios)
Índice da rede: 63.5/100 · apoio 70.0% · carreira 53.8% · segurança 66.7%
Círculos: 4 · participantes: 52

Círculos de apoio:
  Círculo Aurora [apoio mútuo] — 14 mulheres, 4 encontros/mês, presença 86%
  Mães que Estudam [estudo e filhos] — 11 mulheres, 2 encontros/mês, presença 73%
  Empreendedoras do Bairro [negócios] — 19 mulheres, 2 encontros/mês, presença 64%
  Leitura e Escrita [cultura] — 8 mulheres, 4 encontros/mês, presença 52%

Metas de carreira (por prazo):
  35%  Montar portfólio [trabalho] — prazo 21 dias; próximo passo: fotografar os três melhores trabalhos
  60%  Inglês para entrevistas [formação] — prazo 60 dias; próximo passo: simulado com uma parceira
  72%  Terminar o curso técnico [formação] — prazo 90 dias; próximo passo: entregar o projeto final
  48%  Reserva de emergência [finanças] — prazo 180 dias; próximo passo: guardar o próximo extra

Segurança:
  [x] (rede) Contato de emergência salvo e compartilhado com uma pessoa de confiança
  [x] (documentos) Cópias de documentos importantes guardadas fora de casa
  [ ] (digital) Senhas trocadas e autenticação em duas etapas ativada
  [x] (digital) Localização compartilhada só com quem eu escolhi
  [ ] (rede) Plano de saída combinado com uma vizinha
  [x] (finanças) Dinheiro de emergência acessível

Alertas:
  ! círculo Leitura e Escrita com presença de 52% — vale uma escuta sobre o que está pesando
  ! meta "Montar portfólio" vence em 21 dias com 35% — próximo passo: fotografar os três melhores trabalhos
  ! segurança pendente (digital): Senhas trocadas e autenticação em duas etapas ativada
  ! segurança pendente (rede): Plano de saída combinado com uma vizinha

Ressalva: o Mulheres em Rede só organiza informações na sua máquina. Ele não substitui sua rede de apoio, atendimento especializado (jurídico, psicológico ou de saúde) nem serviços de emergência. Em risco imediato, ligue 190; para orientação e denúncia de violência contra a mulher no Brasil, o Ligue 180 é gratuito e sigiloso.
```

## A página

![print da interface](assets/print.png)

Dashboard vinho profundo com rosé de vidro, anéis de presença dos círculos,
pílulas dos três pilares e o índice da rede em número grande.

## Gráfico

![gráfico dos pilares](assets/grafico.svg)

Gerado pelo próprio código (`./bin/ara270 grafico`), byte a byte determinístico.

## Como rodar

Pré-requisito: Rust (cargo) — só biblioteca padrão, zero crates.

```bash
./bin/ara270 demo                     # relatório da demo offline
./bin/ara270 analisar exemplo/rede.json
./bin/ara270 serve                    # http://127.0.0.1:2700
./bin/ara270 grafico assets/grafico.svg
make check                            # testes + gráfico + demo + exemplo
```

### Formato da entrada

Veja [`exemplo/rede.json`](exemplo/rede.json): listas `circulos`
(nome, tema, participantes, encontros_mes, presenca_pct), `metas_carreira`
(titulo, area, progresso_pct, prazo_dias, proximo_passo) e `seguranca`
(item, categoria, feito).

## API local

| Rota | O que devolve |
|---|---|
| `GET /api/health` | `{"ok": true, "agente": "ara270", "porta": 2700}` |
| `GET /api/demo` | relatório completo da demo em JSON (com a ressalva) |
| `POST /api/analisar` | mesmo formato da entrada → relatório em JSON |

## Testes

```bash
cargo test
```

Cobrem núcleo (índice, ordenações, alertas dos três pilares, mascaramento,
ressalva), parser JSON, demo/gráfico determinísticos e o servidor
(health, demo, página, POST, erros 400/404).

## Privacidade

Servidor só em `127.0.0.1`, sem rede externa, sem CDN, sem telemetria.
Dados da demo são fictícios. Informações de segurança são sensíveis por
natureza: o desenho local é justamente para elas nunca precisarem sair
desta máquina.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
