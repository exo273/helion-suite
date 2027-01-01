<div align="center">
  <img src="helion-docs.svg" width="80" alt="">
  <h1>Helion Docs</h1>
  <p><strong>Documentos · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Baixar · 1.0.0-rc.58](https://github.com/exo273/helion-docs/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novidades](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-docs/issues) · DOCX · ODT · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <strong>Português</strong> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

Escreve relatórios com estilos, tabelas e quebras de página. Edita ficheiros DOCX e exporta-os para PDF. Você pode criar e salvar arquivos offline. Sincronização e serviços externos requerem acesso à rede.

[Exemplo editável · DOCX](showcase/pt/report.docx) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.pt.md) · [Guia completo (ES)](MANUAL.md) · [Instalação](#install) · [Compilação e testes](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/pt/dark/docs.webp">
  <img src="showcase/pt/light/docs.webp" width="100%" alt="Relatório anual com vendas por zona e gráfico de colunas">
</picture>

## Exemplo editável

Abre o relatório e alterna entre A4, Carta e Legal. Confirma as quebras de página nas miniaturas antes de guardar o PDF.

## Compatibilidade · Microsoft Word

**DOCX · ODT · PDF** · Sem DOC binário ou documentos criptografados.

[DOCX](Tablas.docx) · [PDF](Tablas.pdf) · [Revision.docx](Revision.docx) · [Revision.pdf](Revision.pdf) (ES)

## Helion Core

Escolha um modelo ou abra um arquivo recente. As aplicações compartilham as configurações de inicialização e impressão.

**Nextcloud** · WebDAV / HTTPS

**MCP** · Escolhe o que o assistente pode ler e revê as sugestões antes de as aplicar. O provedor remoto pode receber textos e arquivos compartilhados. Confira as permissões antes de conectar.

<a name="install"></a>

## Instalação

Versão candidata. Trabalhe com cópias dos seus arquivos.

**AppImage** · Permite a execução nas propriedades do ficheiro e abre-o com um duplo clique.

**Flatpak** · Helion Docs · GNOME 51

```sh
flatpak install --user ./Helion-Docs-1.0.0-rc.58-x86_64.flatpak
```

O GNOME 51 é instalado à parte se necessário. O isolamento pode limitar agentes locais e pastas compartilhadas. Se recebeste um arquivo TAR, extrai primeiro o conteúdo.

<a name="build"></a>

## Compilação e testes

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

Git · Rust 2024 · Cargo · pkg-config · GTK ≥ 4.14 · libadwaita ≥ 1.5 · Cairo · Pango · Hunspell · libsoup 3

```sh
git clone https://github.com/exo273/helion-docs.git
cd helion-docs
cargo build --release --locked
cargo test --locked
```

[Guia completo (ES)](MANUAL.md) · [ATAJOS.md](ATAJOS.md) · [VALIDACION.md](VALIDACION.md) · [RENDIMIENTO.md](RENDIMIENTO.md) · [ROADMAP.md](ROADMAP.md)

## Repositórios

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.pt.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.pt.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.pt.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.pt.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.pt.md) · [Helion Core](vendor/helion-core/)

Como funciona o Helion com os teus ficheiros? Começa pelos exemplos. Se encontrares diferenças, indica a versão, a distribuição e os passos para as reproduzir com dados fictícios.

[GitHub Issues](https://github.com/exo273/helion-docs/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-docs.svg) · [Sticker](helion-docs-sticker.svg)

## Verificar a assinatura

Baixe o pacote e o arquivo .sigstore.json correspondente na mesma pasta. Antes de abrir o pacote, use o Cosign 3 com o nome exato do arquivo. Continue apenas se aparecer `Verified OK`.

```sh
file='Helion-Docs-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-docs/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licença

A Helion Suite é distribuída sob a **AGPL-3.0** para permanecer livre também na nuvem. Ao distribuir uma versão modificada, mantenha a licença e forneça o código-fonte correspondente. Se oferecer essa versão como serviço em rede, ofereça o código gratuitamente a quem interagir com ela remotamente. Seus documentos (XLSX, DOCX, PDF etc.) continuam sendo seus e o uso dos aplicativos não os sujeita à AGPL.

*Os componentes de terceiros mantêm suas licenças originais.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
