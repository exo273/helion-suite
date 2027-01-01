<div align="center">
  <img src="helion-notes.svg" width="80" alt="">
  <h1>Helion Notes</h1>
  <p><strong>Notas · Linux x86_64 &amp; ARM64</strong><br>1.0.0-rc.58 · Rust · GTK 4 · libadwaita</p>
</div>

**[Baixar · 1.0.0-rc.58](https://github.com/exo273/helion-notes/releases/tag/v1.0.0-rc.58)** · [Changelog](CHANGELOG.md) · [Novidades](https://github.com/exo273/helion-suite/blob/main/docs/WHATS_NEW.md) · [Issues](https://github.com/exo273/helion-notes/issues) · Markdown · PDF

<p align="center"><a href="README.es.md">Español</a> · <a href="README.md">English</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.it.md">Italiano</a> · <strong>Português</strong> · <a href="README.nl.md">Nederlands</a> · <a href="README.pl.md">Polski</a> · <a href="README.sv.md">Svenska</a> · <a href="README.cs.md">Čeština</a> · <a href="README.ro.md">Română</a> · <a href="README.el.md">Ελληνικά</a> · <a href="README.uk.md">Українська</a> · <a href="README.ru.md">Русский</a></p>

<p><a href="#install">Instalação</a> · <a href="#language">Idioma e ortografia</a> · <a href="#start">Primeiros passos</a> · <a href="#study">Estudo</a> · <a href="#sync">Nextcloud</a> · <a href="#chat">Conversa e agentes</a> · <a href="#shortcuts">Atalhos de teclado</a></p>

Escreva em blocos, ligue páginas e transforme os seus apontamentos em fichas de estudo. A biblioteca fica no seu computador.

Pode escrever, pesquisar, gerir tarefas, rever fichas e exportar para PDF sem conta nem ligação à Internet. A sincronização e as funções de IA são opcionais.

[Exemplo editável · MD](showcase/pt/notes.md) · [Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.pt.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="showcase/pt/dark/notes.webp">
  <img src="showcase/pt/light/notes.webp" width="100%" alt="Cadernos com capas ilustradas">
</picture>

### AppImage · Flatpak

Versão candidata. Trabalhe com cópias dos seus arquivos.

**AppImage** · Permite a execução nas propriedades do ficheiro e abre-o com um duplo clique.

**Flatpak** · Helion Notes · GNOME 51

```sh
flatpak install --user ./Helion-Notes-1.0.0-rc.58-x86_64.flatpak
```

O GNOME 51 é instalado à parte se necessário. O isolamento pode limitar agentes locais e pastas compartilhadas. Se recebeste um arquivo TAR, extrai primeiro o conteúdo.

<a name="install"></a>

## Instalação

Feche o aplicativo e faça backup de sua biblioteca antes de atualizar. Nunca sobrescreva uma biblioteca existente. Verifique as suas notas antes de voltar a ligar à Nextcloud.

<a name="build"></a>

### Compilar a partir do código-fonte

Instale um compilador C e os seguintes pacotes de desenvolvimento. Graphviz é opcional para diagramas simples.

Git · Rust 2024 + Cargo · `pkg-config` · GTK ≥ 4.12 · libadwaita ≥ 1.5 · GtkSourceView 5 · WebKitGTK 6 · Hunspell 1.7 · libsoup 3

No Arch Linux ou CachyOS, use o comando abaixo. Ignorar o pacote Rust se já usares ferrugem.

```bash
sudo pacman -S --needed base-devel git rust gtk4 libadwaita gtksourceview5 webkitgtk-6.0 libsoup3 graphviz hunspell hunspell-es_es hunspell-en_us
```

[Helion Core](vendor/helion-core/) · `vendor/helion-core`

```bash
git clone https://github.com/exo273/helion-notes.git
cd helion-notes
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-notes" ./helion-notes
./instalar.sh
```

Abra o aplicativo do menu de área de trabalho. O instalador adiciona os recursos do lançador, ícone e editor ao seu perfil de usuário. Os componentes da web já estão construídos.

`~/.local/bin/helion-notes`

<a name="package"></a>

### Pacote pré-compilado

Instale as bibliotecas em tempo de execução listadas acima. Extraia o arquivo e execute o instalador dentro da pasta do aplicativo. Apenas o pacote pré- construído contém o executável.

CachyOS x86-64 · `cd HelionNotes` → `./instalar.sh`

Para atualizar a partir do código fonte, feche o aplicativo, faça backup de seus dados e execute os seguintes comandos.

```bash
git pull --ff-only
cargo build --release --locked
cp "${CARGO_TARGET_DIR:-target}/release/helion-notes" ./helion-notes
./instalar.sh
```

<a name="language"></a>

## Idioma e ortografia

O idioma padrão é o inglês. Use o botão na barra superior para escolher entre os quatorze idiomas listados acima. Aplique a alteração e reinicie o aplicativo. As suas notas permanecem inalteradas.

**Configurações → Geral** → Idioma da interface → Aplicar

**Configurações → Geral** → Verificar ortografia → Idioma de escrita

A linguagem de escrita muda imediatamente e é independente da interface. Clique com o botão direito do mouse em uma palavra sublinhada para corrigi-la, ignorá-la temporariamente ou adicioná-la ao seu dicionário.

O verificador de ortografia offline ignora o código, links e endereços de e-mail. Ele verifica o corpo da nota apenas para soletrar.

Instale os dicionários de que precisa. Você pode usar dicionários do sistema ou aqueles incluídos com SOMENTEOFICICE. Para idiomas adicionais, coloque ambos os arquivos de dicionário UTF-8 na pasta abaixo e reinicie.

Hunspell 1.7 · Debian `libhunspell-dev` · `~/.local/share/helion-notes/dictionaries/` → `es_ES.aff` + `es_ES.dic`

<a name="start"></a>

## Primeiros passos

Execute este comando após a instalação para explorar uma biblioteca de amostras separada.

```bash
~/.local/bin/helion-ejemplos
```

Experimente a tabela, galeria e vistas de Kanban no primeiro exemplo. Edite um bloco no segundo exemplo para ver sua fonte. Inicie o aplicativo normalmente para retornar às suas próprias notas.

**Estudio de color** · **Taller de diagramas**

<a name="book"></a>

### O seu primeiro caderno

1. Escolha um espaço ou crie um para separar trabalho e estudo.

2. Crie uma página, digite um título e pressione Enter. No painel de informações, atribua um nome de notebook. Páginas com o mesmo nome do caderno aparecem juntas.

3. Digite uma barra em uma linha em branco para criar uma subpágina ou um cartão com uma prévia. Use o atalho de página pai para voltar.

4. Abra o painel de estilo e escolha uma ilustração ou uma imagem local para a capa do notebook.

5. Voltem para a biblioteca e abram os cadernos. A aplicação lembra-se da sua escolha de screen ou list view.

**Ctrl+N** → Nova página · `/` → Página ou cartão · **Alt+↑** → Página- pai · **Ctrl+H** → Cadernos

**Editar espaço**

Procurar ícone… · Escritório · Direito · Balança · Medicina · Engenharia · Artes e comunicação · [Lucide](icons/LICENSE-Lucide)

Clique no lápis junto ao espaço para alterar o nome ou o ícone. Antes de eliminar um espaço, o Helion guarda uma cópia local da biblioteca. O nome remoto não muda.

`antes-eliminar-espacio-*.json`

![O seu primeiro caderno](docs/cuadernos.png)

<a name="write"></a>

## Escrita e organização

Abra páginas nas abas, marque os favoritos e visualize tarefas para o espaço atual. A barra lateral mostra subpáginas e cabeçalhos. Pesquisa rápida abrange títulos, cadernos e conteúdo de página.

`[[` → **Enter** · **Ctrl+🖱** · **Ctrl+K**

Digite dois colchetes quadrados de abertura, escolha uma página e pressione Enter. Mantenha Ctrl e clique no link para abri-lo. As ligações sobrevivem às mudanças de título. Apenas subpáginas e cartões pertencem à hierarquia da página no PDF.

Arraste o cabo na margem para mover um bloco. Clique nele para inserir, duplicar, reordenar ou excluir blocos. Opções avançadas de formatação permitem transformar um parágrafo em uma página ou cartão.

`-` · `1.` · `[]` · `#` · `##` · `###` · `>`

Digite um marcador de lista seguido de um espaço. Pressione Enter para continuar a lista ou aba para alterar o nível. Use um a três sinais de haxixe para cabeçalhos ou um sinal maior do que um sinal para uma citação. Digite o texto e pressione Enter.

Selecione o texto para exibir a barra de ferramentas flutuante. Use o painel direito para ajustar alinhamento, indentação, cor do texto e realce. As decorações dos parágrafos têm suas próprias cores.

Foco · Bloco · Moldura · Linha

Escolha uma interface clara ou escura ou siga o tema do sistema. Cada página tem sua própria fonte, espaçamento e fundo. Escolha entre doze temas ou salve sua própria combinação de papel, borda, texto e cores de fundo.

Arraste a tampa para ajustar a colheita. O zoom varia de 100% a 250%.

![Escrita e organização](docs/decoraciones.png)

![Tabelas, coleções e conteúdo técnico](docs/kanban.png)

<a name="tools"></a>

### Tabelas, coleções e conteúdo técnico

- **Quadro · TSV** — Editar células, ordenar colunas, mover linhas e colar dados tabulares do Calc. As tabelas suportam até 200 linhas e 24 colunas de texto simples sem fórmulas de planilha.

- **Coleção · Kanban** — Alternar entre as vistas da tabela, galeria e Kanban dos mesmos registros. Arraste cartas entre colunas para alterar o seu estado.

- **Código · GtkSourceView** — Use números de linha, recuo automático e realce de sintaxe.

- **Graphviz · Mermaid** — Crie diagramas simples e exporte-os como SVG ou edite diagramas da Sereia.

- **Matemática · TeX / MathJax** — Visualizar expressões matemáticas. Os documentos completos do LaTeX não são suportados.

- **Quadro branco · Excalidraw** — Mantenha o desenho editável ao lado de sua visualização.

- **Imagens e ficheiros · PNG, JPEG, `.mmd`, `.mermaid`, `.tex`, `.excalidraw`** — Importar imagens ou arquivos de origem editáveis até 32 MiB.

Os editores web são executados localmente. Salve o bloco para atualizar sua visualização. As fotos são armazenadas como imagens PNG com um tamanho máximo de 1600 × 1200 pixels. Mantenha os originais para resolução completa.

<a name="study"></a>

## Estudo

<a name="cards"></a>

### Fichas e repetição espaçada

Abra uma página e crie uma pergunta e resposta. Você pode selecionar o texto primeiro para usá-lo como resposta. Os cartões estão ligados à sua página de origem e agrupados por espaço. Você pode editá-los ou excluí-los mais tarde.

Revelar a resposta e avaliar como foi difícil lembrar. A primeira revisão utiliza os intervalos abaixo. Intervalos posteriores dependem da sua classificação anterior. O progresso é salvo localmente e revê trabalhos sem IA.

Repetir | Difícil | Bom | Fácil
--- | --- | --- | ---
10 min | 24 h | 48 h | 96 h

<a name="ai"></a>

### Assistente de estudo e escrita

1. Abra o assistente da barra de seleção ou painel de estudo.

2. Escolha uma seleção, página ou caderno. Solicite um resumo, esboço, perguntas, flashcards, ajuda de escrita ou uma tarefa personalizada.

3. Reveja as fontes antes de enviar. Reduzir o escopo se você exceder 50.000 caracteres.

4. Verifique a resposta e citações. Edite o resultado antes de salvá-lo.

Uma nova nota liga-se às fontes. Substituir uma seleção salva uma versão primeiro e insere texto simples. Para salvar flashcards, coloque uma pergunta e responda em cada linha separada por uma barra vertical.

> [!IMPORTANT]
> O envio de fontes compartilha seu texto com o provedor escolhido, mesmo que o espaço não seja compartilhado via MCP. As imagens e as páginas apagadas estão excluídas. A alteração da tarefa, escopo ou provedor limpa o rascunho.

<a name="export"></a>

## Exportação

- **PDF · Ctrl+P** — Exportar a página atual com suas subpáginas visíveis e cartões em ordem. O documento inclui a capa opcional, texto selecionável, decorações, imagens, tabelas e pré-visualizações.

- **HTML** — Exportar apenas a página atual com formatação básica, tabelas, decorações e pré-visualizações estáticas. São excluídas as páginas da capa e das crianças.

Os arquivos PDF são gerados localmente em páginas A4 brancas. Documentos com subpáginas incluem um índice clicável, aninhados marcadores e links de volta para o índice ou página pai. Abra uma subpágina primeiro para exportar apenas esse branch.

<a name="sync"></a>

## Nextcloud

1. **Configurações → Geral** → **Nextcloud**

2. Escolha uma pasta sincronizada pelo cliente da área de trabalho ou cole o endereço HTTPS de uma pasta WebDAV existente. O GNOME lida com autenticação através de GVfs. Mantenha as credenciais fora do endereço.

3. Sincronize agora. No segundo computador, crie um espaço vazio com o mesmo nome, escolha a mesma pasta e sincronize novamente.

4. Verificação automática de sincronização para alterações na inicialização, após edições e a cada minuto enquanto a aplicação está aberta. Voltar para a biblioteca para aplicar downloads.

`Helion-<espacio>.json`

Cada espaço tem um arquivo contendo páginas, lixo, imagens incorporadas e blocos editáveis. Capas externas, flashcards, histórico local, configurações de desktop e permissões MCP estão excluídos.

Conflitos pausam a sincronização automática para esse espaço. Sincronize manualmente para comparar páginas. Baixe uma cópia ou escolha qual versão do espaço inteiro para manter. A outra versão vai para um espaço local separado. Edições simultâneas não são mescladas.

<a name="chat"></a>

## Conversa e agentes

Escolha um provedor para conversar, anexe a página atual como texto ou consulte um espaço compartilhado. Os últimos 16.000 caracteres de conversação fornecem contexto mesmo quando você troca de modos. Limpar a conversa para recomeçar.

- **Codex · `codex exec`** — Usa a sessão de linha de comando local em modo temporário somente leitura com acesso shell e pesquisa web desabilitada.

- **Kiro Crew · `kirocrew chat -m -`** — Utiliza a sessão, ferramentas e permissões do agente instalado.

- **Claude Desktop · Antigravity · Cursor** — Copie a mensagem e abra o cliente. Colar e rever a mensagem antes de enviá-la. Colar a resposta de volta no assistente para editá-la.

- **Hermes Agent · `http://127.0.0.1:8642/v1` · `hermes-agent`** — Inicie o servidor API e verifique o endereço e o modelo padrão.

- **DeepSeek · `DEEPSEEK_API_KEY`** — Digite uma chave API ou use a variável de ambiente. Podem ser aplicadas taxas.

- **Personalizado · Chat Completions** — Digite o endereço base, modelo e chave opcional. Use HTTPS para conexões remotas.

As chaves inseridas na janela são descartadas quando você fecha ou muda os provedores. Apenas o endereço e o modelo são salvos. O servidor deve suportar chamadas de ferramenta ou ter sua própria conexão MCP para usar ferramentas.

<a name="mcp"></a>

### Servidor MCP só de leitura

As duas ferramentas usam entrada padrão e saída. Excluem páginas apagadas e devolvem texto sem dados de imagem.

`helion_search` · `helion_read` · **Configurações → Chat e agentes** → **Partilhar este espaço através do MCP**

Reveja o script antes de executá-lo após a instalação. Ele modifica a configuração de clientes detectados. Reinicie os clientes depois.

Python 3 · [`./conectar-agentes.py`](conectar-agentes.py) · Codex, Claude Desktop, Cursor, Antigravity, Kiro

Para configuração manual, substitua o caminho do exemplo por seu caminho executável absoluto e adapte as configurações ao seu cliente.

```json
{
  "mcpServers": {
    "helion": {
      "command": "/home/usuario/.local/bin/helion-notes",
      "args": ["--mcp"]
    }
  }
}
```

> [!IMPORTANT]
> Activar a partilha apenas para os espaços que deseja que os agentes leiam. Clientes externos podem consultar todos os espaços habilitados. Desligar o compartilhamento para futuras solicitações. O conteúdo previamente compartilhado pode permanecer no histórico do agente. Estas permissões aplicam-se apenas às ferramentas fornecidas por esta aplicação.

<a name="data"></a>

## Dados e recuperação

Todos os espaços partilham uma biblioteca local. Feche a aplicação e copie toda a pasta de dados para outro dispositivo. Faça backup das imagens de capa externa separadamente porque elas são referenciadas pelo caminho. A aplicação não encripta estes ficheiros. Armazene seus backups em um local privado.

`${XDG_DATA_HOME:-$HOME/.local/share}/helion-notes/`

- **`documentos.json`** — Espaços, páginas, blocos, imagens incorporadas e pré-visualizações.

- **`recuperacion.json`** — Cópia de recuperação local oferecida quando o arquivo principal está faltando ou danificado.

- **`versiones/`** — Até 30 versões automáticas e manuais por página.

- **`fichas.json`** — Perguntas, respostas e datas de revisão. Os cartões das páginas apagadas podem permanecer.

- **`antes-nextcloud-*`** — Cópias locais feitas antes de importar da Nextcloud.

- **`words/`** — Dicionários pessoais para cada língua de escrita.

- **`~/.config/helion-notes/language.json`** — Linguagem de interface e preferências ortográficas.

Salve uma versão no painel de informações. No histórico de versões, escolha uma data para abrir uma cópia ou restaurar o conteúdo e design anteriores. A página permanece na sua localização atual.

<a name="shortcuts"></a>

## Atalhos de teclado

Ação | Teclas
--- | ---
Nova página · Guardar · Documentos | Ctrl+N · Ctrl+S · Ctrl+H
Procure suas notas · Abrir página | Ctrl+F · Ctrl+K
Documentos · Formato | Ctrl+L · Ctrl+R
Próxima · Anterior · Fechar página | Ctrl+Tab · Ctrl+Shift+Tab · Ctrl+W
Página- pai | Alt+↑
Inserir | Ctrl+Space · `/`
Página da Ligação · Abrir página | `[[` · Ctrl+🖱
Negrito · Itálico · Sublinhado | Ctrl+B · Ctrl+I · Ctrl+U
Aumentar o travessão · Diminuir o indentação | Tab · Shift+Tab
Tarefa | Ctrl+Enter
Mover o bloco para cima · Mover bloco para baixo | Alt+Shift+↑ · Alt+Shift+↓
Desfazer · Refazer | Ctrl+Z · Ctrl+Y
Exportar para PDF | Ctrl+P

<a name="dev"></a>

## Desenvolvimento

Execute as verificações de formatação, testes e aplicação de amostra da raiz do projeto.

```bash
cargo fmt --check
cargo test --locked
HELION_EJEMPLOS=1 cargo run --locked
```

Apenas instale Node.js e npm se você quiser reconstruir os componentes da web.

```bash
cd engines
npm ci
bash prepare.sh
```

[src/](src/) · [engines/](engines/) · [Manual em espanhol](LEEME.md) · [Licenças](engines/licenses/)

## Repositórios

[Helion Suite](https://github.com/exo273/helion-suite/blob/main/README.pt.md) · [Helion Docs](https://github.com/exo273/helion-docs/blob/main/README.pt.md) · [Helion Sheets](https://github.com/exo273/helion-sheets/blob/main/README.pt.md) · [Helion Slides](https://github.com/exo273/helion-slides/blob/main/README.pt.md) · [Helion Notes](https://github.com/exo273/helion-notes/blob/main/README.pt.md) · [Helion Core](vendor/helion-core/)

Como funciona o Helion com os teus ficheiros? Começa pelos exemplos. Se encontrares diferenças, indica a versão, a distribuição e os passos para as reproduzir com dados fictícios.

[GitHub Issues](https://github.com/exo273/helion-notes/issues/new?template=feedback.md) · [CONTRIBUTING.md](CONTRIBUTING.md) · [SVG](helion-notes.svg) · [Sticker](helion-notes-sticker.svg)

## Verificar a assinatura

Baixe o pacote e o arquivo .sigstore.json correspondente na mesma pasta. Antes de abrir o pacote, use o Cosign 3 com o nome exato do arquivo. Continue apenas se aparecer `Verified OK`.

```sh
file='Helion-Notes-1.0.0-rc.58-x86_64.AppImage'
cosign verify-blob --bundle "$file.sigstore.json" \
  --certificate-identity 'https://github.com/exo273/helion-notes/.github/workflows/sign.yml@refs/heads/main' \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' "$file"
```

[Cosign](https://docs.sigstore.dev/cosign/system_config/installation/) · [Sigstore](.github/workflows/sign.yml)

## Licença

A Helion Suite é distribuída sob a **AGPL-3.0** para permanecer livre também na nuvem. Ao distribuir uma versão modificada, mantenha a licença e forneça o código-fonte correspondente. Se oferecer essa versão como serviço em rede, ofereça o código gratuitamente a quem interagir com ela remotamente. Seus documentos (XLSX, DOCX, PDF etc.) continuam sendo seus e o uso dos aplicativos não os sujeita à AGPL.

*Os componentes de terceiros mantêm suas licenças originais.*

[AGPL-3.0-only](LICENSE) · [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)
