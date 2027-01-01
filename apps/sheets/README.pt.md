<div align="center">
  <img src="helion-sheets.svg" width="88" alt="">
  <h1>Helion Sheets</h1>
  <p><strong>Planilha nativa para Linux</strong><br>1.0 RC58 · Linux · Rust · GTK 4 · libadwaita</p>
  <p><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <strong>Português</strong> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>
  <p><a href="#start">Instalação</a> · <a href="#excel">Compatibilidade com o Excel</a> · <a href="#bench">Desempenho</a> · <a href="MANUAL.md">Manual (ES)</a></p>
</div>

**[Baixar · 1.0.0-rc.58](https://github.com/exo273/helion-sheets/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novidades](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-sheets/issues) · XLSX · ODS · CSV

Versão candidata. Trabalhe com cópias dos seus arquivos.

Abra arquivos do Excel no Linux e crie relatórios com o [IronCalc](https://github.com/ironcalc/IronCalc) e a faixa de opções compacta da Helion.

![Helion Sheets — Recursos](editor.png)

## Recursos

- Edite células com F2, preencha intervalos, aplique formatos e confira erros e vínculos. Alt+↓ abre filtros e listas de validação.
- Agrupe datas e horas, crie campos calculados e conecte tabelas dinâmicas com segmentações e linhas do tempo. Os intervalos de origem podem crescer automaticamente.
- Abra XLSX, XLSM, CSV e TSV. Salve uma cópia XLSX ou exporte em CSV e PDF. Alt+F8 mostra VBA e VBScript sem executar código. Cópias XLSX perdem as macros.
- O Helion Core sincroniza arquivos com o Nextcloud e conecta agentes via chat ou MCP. O conteúdo compartilhado pode incluir linhas filtradas.

**Exemplos** · [Ventas.xlsx](Ventas.xlsx) · [Pedidos.xlsx](Pedidos.xlsx) · [Resumen.xlsx](Resumen.xlsx) · [Presupuesto.xlsx](Presupuesto.xlsx)

Em **Ventas.xlsx**, altere D3 de 6 para 10. F3 passa de 450 para 750 e os dois gráficos são atualizados. Ctrl+Z desfaz a alteração.

**Guia em espanhol** · [Atalhos de teclado](MANUAL.md#teclado) · [Recuperação automática](MANUAL.md#apertura-y-recuperación) · [Impressão e PDF](MANUAL.md#impresión-y-pdf) · [Agentes e Nextcloud](MANUAL.md#helion-core)

<details>
<summary>Tabelas dinâmicas, gráficos, impressão e macros</summary>

![Agrupe datas e horas, crie campos calculados e conecte tabelas dinâmicas com segmentações e linhas do tempo](dinamica.png)
![Exemplos — Ventas](grafico.png)
![PDF](impresion.png)
![VBA](macros.png)

</details>

<a name="excel"></a>

## Compatibilidade com o Excel

| Teste | Resultado |
| --- | ---: |
| Funções testadas localmente | 509 / 524 (97,14 %) |
| Fórmulas coincidentes · detecção automática, 15 arquivos | 25 319 / 25 319 |
| Vírgula decimal forçada · 14 arquivos públicos | 8 659 / 8 670 |
| 33 previsões ETS · diferença percentual absoluta média / máxima | 0,6925 % / 3,3458 % |

Comparação com os valores armazenados ao abrir e reabrir. A cobertura do catálogo não mede a paridade geral. Quinze funções exigem serviços adicionais. ETS é aproximado. O Excel para a Web manteve os sete subtotais e o total de 4.520.

[Excel · ETS · VBA (ES)](COMPATIBILITY.md) · [524 (EN / ES)](COMPATIBILITY.md#índice-de-funciones-del-motor)

<a name="bench"></a>

## Desempenho

100.004 células e 25.000 multiplicações. Dez execuções após aquecimento, sem interface nem acesso ao disco. O tempo do Excel não foi medido. F9 mede o recálculo.

| Operação | Mediana (ms) | Min – Max (ms) |
| --- | ---: | ---: |
| Importar CSV e calcular | **346,71** | 339,30 – 359,61 |
| Recalcular sem alterações | **10,90** | 10,85 – 11,34 |
| Cópia em memória | **12,94** | 12,29 – 14,67 |
| Reabrir XLSX em memória | **884,25** | 867,35 – 901,81 |

[RC23.2 · CSV · 10 medições](benchmarks/rc23.2.csv) · [files::tests::large_import](src/files.rs) · [Rust 1.101.0 · x86_64 · Xeon E5-2650 v2](BENCHMARKS.md)

<a name="start"></a>

## Instalação

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Pango · Cairo · libsoup 3 · [Helion Core](vendor/helion-core/)

```sh
git clone https://github.com/exo273/helion-sheets.git
cd helion-sheets
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo test --locked
cargo build --release --locked
./target/release/helion-sheets --install
```

Escolha entre 14 idiomas em **Exibir → Idioma** e reinicie o Sheets. O idioma padrão é o inglês.

[Helion Core](vendor/helion-core/) · [Docs](https://github.com/exo273/helion-docs) · [Slides](https://github.com/exo273/helion-slides) · [Notes](https://github.com/exo273/helion-notes)

[Manual (ES)](MANUAL.md) · [Roadmap](ROADMAP.md) · [Git](CONTRIBUTING.md) · [SVG](helion-sheets.svg) · [Sticker](helion-sheets-sticker.svg)

## Verificar a assinatura

Baixe o pacote e o arquivo .sigstore.json correspondente na mesma pasta. Antes de abrir o pacote, use o Cosign 3 com o nome exato do arquivo. Continue apenas se aparecer `Verified OK`.

```sh
file='Helion-Sheets-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-sheets/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licença

A Helion Suite é distribuída sob a **AGPL-3.0** para permanecer livre também na nuvem. Ao distribuir uma versão modificada, mantenha a licença e forneça o código-fonte correspondente. Se oferecer essa versão como serviço em rede, ofereça o código gratuitamente a quem interagir com ela remotamente. Seus documentos (XLSX, DOCX, PDF etc.) continuam sendo seus e o uso dos aplicativos não os sujeita à AGPL.

*Os componentes de terceiros mantêm suas licenças originais. O Helion Sheets usa IronCalc sob MIT ou Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
