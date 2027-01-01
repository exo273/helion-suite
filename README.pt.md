<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <strong>Português</strong> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

![Helion Suite · O teu escritório no Linux.](assets/pt/cover.png)

# Helion Suite

**[Baixar · 1.0.0-rc.58](https://github.com/exo273/helion-suite/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novidades](docs/WHATS_NEW.md) · [OpenDocument · RC16 → RC58](docs/OPENDOCUMENT.md) · [CLI](docs/CLI.md) · [Issues](https://github.com/exo273/helion-suite/issues) · Linux x86_64 · ARM64 (QEMU) · OpenDocument (ODT, ODS, ODP)

Escreve documentos, analisa dados, cria apresentações e toma notas. Quatro aplicações nativas que funcionam offline.

**Linux x86_64 · Rust · GTK 4 · libadwaita · AppImage · Flatpak**

[Anúncio](docs/ANNOUNCEMENT.pt.md) · [Instalação](#install) · [Desempenho](#bench) · [Repositórios](#repos)

## Aplicações

| Helion | Compatibilidade | RC | Exemplo editável |
| --- | --- | --- | --- |
| <img src="assets/icons/docs.svg" width="22" alt=""> [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.pt.md) | DOCX · PDF | 1.0.0-rc.58 | [DOCX](examples/pt/report.docx) |
| <img src="assets/icons/sheets.svg" width="22" alt=""> [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.pt.md) | XLSX · CSV | 1.0.0-rc.58 | [XLSX](examples/pt/sales.xlsx) |
| <img src="assets/icons/slides.svg" width="22" alt=""> [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.pt.md) | MSLIDE · PPTX · ODP | 1.0.0-rc.58 | [MSLIDE](examples/pt/deck.mslide) |
| <img src="assets/icons/notes.svg" width="22" alt=""> [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.pt.md) | Markdown · PDF | 1.0.0-rc.58 | [MD](examples/pt/notes.md) |

### Docs · Documentos

Escreve relatórios com estilos, tabelas e quebras de página. Edita ficheiros DOCX e exporta-os para PDF. Abre o relatório e alterna entre A4, Carta e Legal. Confirma as quebras de página nas miniaturas antes de guardar o PDF.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/pt/dark/docs.webp">
  <img src="assets/pt/light/docs.webp" width="100%" alt="Relatório anual com vendas por zona e gráfico de colunas">
</picture>


### Sheets · Folhas de cálculo

Compare valores com barras de dados nas células. Analise pedidos com filtros, fórmulas e tabelas dinâmicas. Com 16 trimestres de vendas de exemplo, o Sheets estima os quatro seguintes com FORECAST.ETS.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/pt/dark/sheets.webp">
  <img src="assets/pt/light/sheets.webp" width="100%" alt="Pedidos com gráficos de colunas, de linhas e de anel por região">
</picture>


### Slides · Apresentações

Apresenta resultados com gráficos 3D, transições e notas do orador. Ajusta as cores e a iluminação na pré-visualização. Usa um modelo global de diapositivos, organiza os objetos por camadas e ensaia com as notas do orador. Guarda uma cópia em PPTX ou ODP e verifica o resultado.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/pt/dark/slides.webp">
  <img src="assets/pt/light/slides.webp" width="100%" alt="Resultados trimestrais com gráficos de colunas e de anel">
</picture>

[Dê profundidade aos dados](assets/pt/light/materials.webp) · [3D](assets/pt/dark/materials.webp)


### Notes · Notas

Organize notas, ligue páginas e crie cartões de memória. Identifique cada caderno pela sua capa. Escolha uma pasta ao salvar. Os cadernos de notas são armazenados localmente com sincronização opcional via Nextcloud.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/pt/dark/notes.webp">
  <img src="assets/pt/light/notes.webp" width="100%" alt="Cadernos com capas ilustradas">
</picture>

## Helion Core

- **Docs · Sheets · Slides** — Escolha um modelo ou abra um arquivo recente. As aplicações compartilham as configurações de inicialização e impressão.
- **Nextcloud** — Conecte uma pasta sincronizada ou seu servidor WebDAV. Você também pode sincronizar notebooks inteiros.
- **MCP** — Escolhe o que o assistente pode ler e revê as sugestões antes de as aplicar. O provedor remoto pode receber textos e arquivos compartilhados. Confira as permissões antes de conectar.

<a name="install"></a>

## Instalação

Versão candidata. Trabalhe com cópias dos seus arquivos.

**AppImage** · Permite a execução nas propriedades do ficheiro e abre-o com um duplo clique.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

O GNOME 51 é instalado à parte se necessário. O isolamento pode limitar agentes locais e pastas compartilhadas. Se recebeste um arquivo TAR, extrai primeiro o conteúdo.

### Compatibilidade

Você pode abrir DOCX, XLSX e arquivos PPTX. Formatação avançada pode variar. Verifique uma cópia antes de compartilhar.

- **Docs** — Sem DOC binário ou documentos criptografados.
- **Sheets** — Confira macros, conexões externas e previsões ETS nos dados originais.
- **Slides** — Guarde o original MSLIDE para manter materiais e slide mestre.
- **Notes** — O arquivo do Notes é uma cópia em Markdown do texto sem capas.

<a name="bench"></a>

## Desempenho

Mediana de 5 aberturas com perfil novo e cache do sistema ativo. Janela visível no Xvfb e memória do processo principal um segundo depois. Binário nativo sem pacote.

Linux x86_64 · Xeon E5-2650 v2 · GTK Cairo

| Helion | Arranque | RSS | Exemplo editável |
| --- | ---: | ---: | ---: |
| Docs | 318 ms | 174 MiB | DOCX · 390 ms |
| Sheets | 287 ms | 169 MiB | XLSX · 308 ms |
| Slides | 327 ms | 192 MiB | MSLIDE · 474 ms |
| Notes | 556 ms | 215 MiB | — |

[Arranque · CSV](docs/startup.csv) · [Sheets RC 23.2 · CSV](docs/helion-sheets-rc23.2.csv)

<a name="repos"></a>

## Repositórios

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.pt.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.pt.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.pt.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.pt.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.pt.md) · [Helion Core](https://github.com/exo273/helion-docs/tree/main/vendor/helion-core) · [gethelion.app](https://gethelion.app)

Como funciona o Helion com os teus ficheiros? Começa pelos exemplos. Se encontrares diferenças, indica a versão, a distribuição e os passos para as reproduzir com dados fictícios.

## Verificar a assinatura

Baixe o pacote e o arquivo .sigstore.json correspondente na mesma pasta. Antes de abrir o pacote, use o Cosign 3 com o nome exato do arquivo. Continue apenas se aparecer `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-suite/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licença

A Helion Suite é distribuída sob a **AGPL-3.0** para permanecer livre também na nuvem. Ao distribuir uma versão modificada, mantenha a licença e forneça o código-fonte correspondente. Se oferecer essa versão como serviço em rede, ofereça o código gratuitamente a quem interagir com ela remotamente. Seus documentos (XLSX, DOCX, PDF etc.) continuam sendo seus e o uso dos aplicativos não os sujeita à AGPL.

*Os componentes de terceiros mantêm suas licenças originais. O Helion Sheets usa IronCalc sob MIT ou Apache-2.0.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
