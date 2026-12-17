# Ferrum Wallet — Carteira de Investimentos Fullstack com Rust

Projeto acadêmico da DIO, inspirado e evoluído a partir do [repositório oficial](https://github.com/digitalinnovationone/rust-fullstack-carteira-investimentos). Desenvolvido para praticar Rust Fullstack, API REST, PostgreSQL, autenticação e interface renderizada no servidor.

## Visão geral

Permite cadastrar uma conta de usuário, autenticar-se, acompanhar ativos de um catálogo global e gerenciar posições individuais. O dashboard calcula o patrimônio estimado e a distribuição percentual da carteira com base nos preços cadastrados.

- Registro, login e logout.
- Autenticação por JWT e cookies.
- Catálogo de ativos: listar, cadastrar e atualizar via API REST (escrita protegida por token administrativo).
- Adicionar, editar e remover posições pela interface web.
- Quantidades individuais por usuário com isolamento no PostgreSQL.
- Resumo do patrimônio e distribuição de ativos.
- Validações de entrada, testes unitários, testes SQLx e roteiro HTTP.
- Migrations automáticas no início da aplicação.

Os preços iniciais são fictícios e não correspondem a cotações atuais. A aplicação não compra nem vende ativos, não oferece recomendações financeiras e não movimenta dinheiro.

## Tecnologias

| Tecnologia | Finalidade |
| --- | --- |
| Rust (Edition 2024) | Backend e regras de negócio |
| Axum 0.8 | API REST e rotas web |
| Tokio | Runtime assíncrono |
| SQLx 0.8 | Pool de conexões, queries parametrizadas, migrations e testes |
| PostgreSQL 16 | Banco relacional |
| Askama | Templates HTML renderizados no servidor |
| JWT / jwt-simple | Autenticação |
| password-auth | Hash de senhas |
| Docker Compose | Banco local e execução fullstack opcional |
| Tracing / thiserror | Logs e tratamento de erros |

## Executar no Windows (recomendado: Docker)

Pré-requisitos: Docker Desktop ou Rancher Desktop com Docker Compose, PowerShell e acesso à internet para baixar imagens e dependências. Esta opção não exige instalar um compilador Rust no Windows.

Extraia o ZIP para uma pasta, abra um PowerShell nessa pasta (a que contém Cargo.toml) e execute:

```powershell
# Gera um .env local e inicia o banco
powershell -ExecutionPolicy Bypass -File .\scripts\setup.ps1

# Compila e inicia a aplicação dentro do Docker
docker compose --profile fullstack up -d --build

# Acompanhe a inicialização
docker compose logs -f app
```

A primeira compilação pode demorar alguns minutos. Acesse **http://localhost:3000**. Não misture localhost e 127.0.0.1: a origem deve corresponder a APP_ORIGIN.

1. Clique em Cadastre-se.
2. Crie um usuário com 3 a 50 caracteres e uma senha de 8 a 128 caracteres.
3. Selecione um ativo do catálogo e informe a quantidade.
4. Confira patrimônio, total de unidades e alocação.
5. Edite ou remova uma posição e observe o recálculo.
6. Crie uma segunda conta para verificar que as posições são independentes.

Para parar mantendo os dados:

```powershell
docker compose --profile fullstack down
```

Não utilize `down -v` se quiser preservar o banco.

## Executar com Cargo no Windows

Pré-requisitos adicionais: toolchain Rust estável recente, Visual Studio Build Tools com C++, CMake e Clang/LLVM disponíveis no PATH (dependências criptográficas nativas do jwt-simple).

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\setup.ps1
rustc --version
cargo --version
docker compose ps
cargo run --locked
```

Abra http://localhost:3000. A aplicação original usava macros SQLx com consulta ao banco durante a compilação. A evolução usa consultas dinâmicas tipadas com `query_as` e `FromRow`, portanto a compilação não requer um banco conectado; ele deve estar online para executar o aplicativo e testes de integração. As migrations são aplicadas automaticamente na inicialização.

Para usar a variante Cargo, pare antes o container app se ele estiver rodando: `docker compose --profile fullstack stop app`.

## Executar no Linux / WSL2

```bash
bash scripts/setup.sh
docker compose --profile fullstack up -d --build
docker compose logs -f app
```

Ou use `cargo run --locked` após instalar Rust e dependências nativas (em Debian/Ubuntu, por exemplo, build-essential, cmake, clang, libclang-dev, pkg-config e libssl-dev).

## Configuração

O script de setup gera o arquivo .env com chaves aleatórias. O arquivo .env.example contém apenas modelo; não envie segredos reais ao GitHub.

| Variável | Finalidade |
| --- | --- |
| DATABASE_URL | Conexão local SQLx (localhost:5433); no container, db:5432 |
| JWT_SECRET | Chave aleatória para assinar tokens |
| ADMIN_SECRET | Token administrativo para cadastrar/editar o catálogo |
| APP_ORIGIN | Origem permitida para mutações baseadas em cookie |
| COOKIE_SECURE | false em HTTP local, true sob HTTPS |
| BIND_ADDR | Endereço de escuta |
| SEED_DEMO | true insere cinco preços fictícios de exemplo |

Banco local: host localhost, porta 5433, database wallet, usuário wallet, senha wallet_local_password. As credenciais são apenas para demonstração local e os serviços ficam vinculados à interface loopback. Caso a porta esteja ocupada, ajuste compose.yml e DATABASE_URL juntos.

## Arquitetura

```mermaid
flowchart TD
    U["Navegador"] --> A["Axum: rotas web e REST"]
    A --> T["Askama: HTML"]
    A --> S["Autenticação JWT / cookies"]
    A --> P["Portfolio: validação e cálculo em centavos"]
    A --> R["Repository: SQLx / PgPool"]
    R --> D["PostgreSQL"]
    D --> X["users"]
    D --> Y["assets"]
    D --> Z["holdings"]
```

A interface usa HTML e CSS nativos; não depende de Node.js ou CDN.

```text
rust-fullstack-carteira-investimentos/
├── .env.example
├── .gitignore
├── Cargo.toml
├── Cargo.lock
├── compose.yml
├── Dockerfile
├── migrations/
│   ├── ...create_assets.up.sql
│   ├── ...create_users.up.sql
│   └── ...create_holdings.up.sql
├── scripts/
│   ├── setup.ps1
│   ├── setup.sh
│   ├── seed.sql
│   └── smoke_test.py
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── models.rs
│   ├── repository.rs
│   ├── portfolio.rs
│   ├── error.rs
│   ├── auth/
│   └── routes/
├── templates/
│   ├── base.html
│   ├── styles.html
│   ├── login.html
│   └── dashboard.html
├── .github/workflows/ci.yml
└── README.md
```

## Modelo de Dados

```mermaid
erDiagram
    users ||--o{ holdings : possui
    assets ||--o{ holdings : representa
    users {
        bigint id PK
        text username UK
        text password_hash
    }
    assets {
        bigint id PK
        text name UK
        double unit_value
    }
    holdings {
        bigint user_id PK, FK
        bigint asset_id PK, FK
        integer quantity
    }
```

A chave composta user_id + asset_id impede duplicação de posições. O catálogo original foi preservado, com preço unitário em DOUBLE PRECISION. Para o cálculo da carteira, os preços validados em até duas casas decimais são convertidos a centavos inteiros; a quantidade é multiplicada por esse valor. A limitação deliberada é que não há ativos fracionários. Uma aplicação financeira de produção deveria usar NUMERIC ou inteiros de escala explícita também no banco e definir política de arredondamento para cada tipo de ativo.

Exemplo:
- PETR4: 10 × R$ 38,25 = R$ 382,50.
- ITUB4: 5 × R$ 35,80 = R$ 179,00.
- Patrimônio total: R$ 561,50.

O valor é uma estimativa de mercado com os preços cadastrados, e não o custo de aquisição nem a rentabilidade histórica.

## API REST

| Método | Rota | Autenticação | Descrição |
| --- | --- | --- | --- |
| GET | /api/health | Pública | Health básico do processo |
| GET | /api/assets | Pública | Listar catálogo |
| POST | /api/assets | Bearer admin | Cadastrar ativo |
| PATCH | /api/assets | Bearer admin | Atualizar ativo pelo id |
| GET | /api/portfolio | Cookie JWT | Resumo individual |
| PUT | /api/portfolio/{asset_id} | Cookie JWT + Origin | Criar/substituir quantidade |
| DELETE | /api/portfolio/{asset_id} | Cookie JWT + Origin | Remover posição |

Exemplos PowerShell 5.1 (aplicação em execução):

```powershell
Invoke-RestMethod http://localhost:3000/api/health
Invoke-RestMethod http://localhost:3000/api/assets

$adminSecret = ((Get-Content .env | Where-Object { $_ -like 'ADMIN_SECRET=*' }) -split '=', 2)[1]
$headers = @{ Authorization = "Bearer $adminSecret" }

$asset = Invoke-RestMethod -Method Post `
  -Uri http://localhost:3000/api/assets `
  -Headers $headers -ContentType 'application/json' `
  -Body (@{ name = 'DEMO11'; unit_value = 25.50 } | ConvertTo-Json)

Invoke-RestMethod -Method Patch `
  -Uri http://localhost:3000/api/assets `
  -Headers $headers -ContentType 'application/json' `
  -Body (@{ id = $asset.id; unit_value = 28.00 } | ConvertTo-Json)
```

Execute a criação uma única vez por nome; duplicatas retornam 409. O token administrativo não é enviado à interface do usuário comum. Para testar a carteira autenticada via HTTP, use o script de smoke test abaixo.

## Testes

Com o PostgreSQL local ativo, no PowerShell:

```powershell
$env:DATABASE_URL = 'postgres://wallet:wallet_local_password@localhost:5433/wallet'
cargo check --locked
cargo test --locked
```

No Linux:

```bash
export DATABASE_URL=postgres://wallet:wallet_local_password@localhost:5433/wallet
cargo check --locked
cargo test --locked
```

Os testes SQLx criam bancos de teste isolados e aplicam as migrations. Use somente um PostgreSQL local dedicado (a imagem do Compose permite criação de bancos). Não redefina DATABASE_URL para banco corporativo ou produção.

Teste HTTP ponta a ponta, com a aplicação já em execução e Python 3.9+:

```powershell
python scripts/smoke_test.py
```

O roteiro cria usuários e um ativo fictícios, verifica autenticação, autorização administrativa, atualização de preço, validação de quantidade, cálculo em centavos, isolamento, proteção de origem, remoção e logout. Ele deixa os usuários e o ativo de teste no banco local.

| Cenário automatizado | Resultado esperado |
| --- | --- |
| Carteira vazia | R$ 0,00 |
| 3 unidades a R$ 12,34 | R$ 37,02 |
| Alterar preço para R$ 20,00 | R$ 60,00 |
| Quantidade 0 | HTTP 400 |
| Operação sem login | HTTP 401 |
| Outra origem | HTTP 403 |
| Conta diferente | Não vê a posição de outro usuário |
| JWT com chave errada | Rejeitado |
| Remover posição | Patrimônio é recalculado |

Workflow GitHub Actions incluído: verifica o build e executa os testes em PostgreSQL dedicado após publicar. Também é possível rodar `cargo fmt` e `cargo clippy` localmente.

## Segurança e escopo

- Senhas são armazenadas somente como hash; as operações de hash são executadas em tarefas bloqueantes separadas.
- Chaves JWT e administrativa vêm de variáveis de ambiente; chaves de exemplo não são aceitas.
- JWT com validade de 60 minutos e cookies HttpOnly, SameSite=Strict, Path=/.
- Validação de origem nas operações mutáveis que usam cookies.
- SQL parametrizado; nunca se concatena entrada de usuário em SQL.
- Carteira filtrada pela identidade do JWT, e não por um ID de usuário informado no formulário.
- Templates Askama escapam valores HTML.
- Erros internos são registrados no servidor e não retornam detalhes SQL ao cliente.
- Para produção seriam necessários TLS, gestão de segredos, rate limiting/login throttling, revogação de sessão, monitoramento, auditoria, política de backup e revisão de segurança. Este projeto não deve ser publicado diretamente como serviço financeiro real.

## O que foi evoluído em relação à base

- A página inicial de saudação tornou-se um dashboard com posições e alocação.
- Modelo de carteira com relação usuário–ativo e quantidade.
- Cálculo monetário em centavos inteiros.
- Formulários para inclusão, atualização e remoção.
- Cadastro separado do login e proteção de sessão.
- Validações de preço, quantidade, nome e origem.
- Segredos fora do código e .env ignorado pelo Git.
- Inicialização das migrations e configuração do PostgreSQL 16 com dados persistentes.
- Testes adicionais, documentação, Dockerfile e workflow CI.

## Aprendizado do desafio

O exercício permite praticar separação de responsabilidades, Ownership e Borrowing, structs, Result, async/await, extractors do Axum, SQL parametrizado, segurança de autenticação, migrations, testes e renderização HTML server-side.

Sugestão para apresentar a entrega: execute localmente, tire uma captura do dashboard preenchido e descreva com suas próprias palavras o que aprendeu. Não declare que os testes passaram sem executá-los.

## Publicar minha versão no GitHub

Crie primeiro um repositório vazio na sua conta, por exemplo `rust-fullstack-carteira-investimentos`, sem README inicial, e depois rode, na pasta extraída:

```powershell
git init
git add .
git status
git commit -m "feat: evolui carteira de investimentos fullstack com Rust"
git branch -M main
git remote add origin https://github.com/fhocevar/rust-fullstack-carteira-investimentos.git
git push -u origin main
```

O ZIP não contém .git, credenciais reais nem binários compilados. O endereço acima é um exemplo de destino pessoal; é necessário criar o repositório primeiro. Atribuição: projeto base da Digital Innovation One (DIO), com modificações educacionais descritas neste README. Confira os termos de uso da base antes de redistribuí-la; não foi localizada licença explícita no repositório consultado.

## Status de validação da entrega

O ambiente de preparação do ZIP não possuía Rust, Docker ou PostgreSQL, e o acesso direto a downloads externos era restrito. Portanto não foi possível compilar, iniciar o servidor ou executar os testes Rust/SQLx/HTTP. A estrutura, os arquivos de configuração, as referências de templates e a integridade do pacote foram verificados. Execute os comandos acima para homologação local.
