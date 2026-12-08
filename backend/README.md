# CApp Backend

Backend da plataforma **CApp**, responsável por fornecer a API utilizada pelo aplicativo móvel e por futuros clientes web.

O backend concentra as regras de negócio da plataforma, incluindo:

- autenticação e identidade acadêmica;
- gerenciamento de Centros Acadêmicos;
- contexto ativo de CA;
- perfis administrativos e permissões;
- notícias;
- eventos;
- demandas;
- materiais acadêmicos;
- eleições;
- FAQ;
- apadrinhamento;
- funcionalidades de governança.

O sistema é desenvolvido em **Rust** seguindo uma arquitetura de **Modular Monolith**, organizada por domínios de negócio e baseada na separação entre regras de negócio, casos de uso e detalhes de infraestrutura.

---

# Arquitetura

O backend é organizado em módulos de negócio:

```
src/

├── modules/
├── infrastructure/
├── api/
├── shared/
└── config/
```

Cada módulo possui suas próprias camadas:

```
module/

├── domain/
├── application/
├── infrastructure/
└── api/
```

As dependências entre camadas apontam para as regras de negócio e os contratos internos. No esquema abaixo, `A → B` significa que o código de `A` conhece e depende de `B`:

```
API → Application → Domain
Infrastructure → Application
Infrastructure → Domain
```

Os contratos de persistência e de acesso a serviços externos são definidos como traits nas camadas internas. Contratos necessários aos casos de uso ficam em `Application`; contratos que fazem parte do modelo de domínio podem ficar em `Domain`. A `Infrastructure` implementa esses contratos. O `Domain` permanece independente de `Application` e `Infrastructure`.

A direção das dependências é diferente do fluxo de chamadas durante a execução. Por exemplo, um caso de uso em `Application` pode chamar `UserRepository::save`, cuja implementação em `Infrastructure` executa SQL. O caso de uso conhece apenas a trait `UserRepository`; a implementação concreta conhece essa trait e os detalhes de acesso ao banco.

A inicialização da aplicação atua como ponto de composição: instancia os adaptadores de infraestrutura e os fornece aos casos de uso. Assim, os casos de uso recebem suas dependências sem precisar construir um repositório PostgreSQL ou um cliente de serviço externo.

Os módulos que agrupam erros usam o nome `error`, inclusive quando definem vários tipos de erro.

Ao chamar uma função livre de outro módulo do backend, importe o módulo e
qualifique a chamada, como `commands::configure_initial_mandate(...)`. Importe
structs, enums e traits diretamente e use seus nomes no código, como
`ConfigureInitialMandateCommand` e `AcademicCenterStatus::Active`. Use um
alias se dois módulos ou tipos tiverem o mesmo nome no arquivo.

---

# Princípios arquiteturais

## Modular Monolith

O backend é implementado como um único serviço dividido internamente em módulos independentes.

Essa abordagem permite:

- reduzir complexidade operacional;
- manter consistência entre funcionalidades;
- compartilhar regras comuns;
- facilitar evolução futura.

Caso o sistema cresça significativamente, módulos específicos podem ser extraídos para serviços independentes.

---

# Separação de responsabilidades

## Domain

Contém as regras de negócio do sistema.

Entidades e regras aplicam as validações e transições do negócio. A coordenação de consultas e persistência normalmente cabe aos casos de uso em `Application`.

As entidades atuais de identidade usam `sqlx::FromRow` e `sqlx::Type` para mapeamento direto. Esse é um acoplamento explícito e limitado aos metadados de persistência; consultas SQL, pools e transações ficam na infraestrutura. Portanto, a implementação não segue independência absoluta de bibliotecas de persistência.

As regras de domínio não executam consultas nem conhecem:

- conexões ou transações de banco de dados;
- HTTP;
- Firebase;
- serviços externos.

Exemplos:

- regras de publicação;
- permissões;
- estados eleitorais;
- validações de negócio.

---

## Application

Contém os casos de uso da aplicação.

Coordena as regras de `Domain` e as operações de persistência ou integração por meio dos contratos internos, sem depender das implementações concretas de `Infrastructure`.

Responsável por coordenar operações como:

- criar notícia;
- aprovar publicação;
- cadastrar evento;
- realizar inscrição;
- executar processos eleitorais.

---

## Infrastructure

Contém as implementações técnicas dos contratos definidos em `Application` ou `Domain`, incluindo consultas SQL e comunicação com serviços externos.

Exemplos:

- PostgreSQL;
- Firebase Authentication;
- Microsoft Graph;
- armazenamento de arquivos.

---

## API

Responsável pela comunicação externa.

Inclui:

- rotas HTTP;
- handlers;
- DTOs;
- respostas.

---

# Estrutura de diretórios

```
src/

├── modules/
├── infrastructure/
├── api/
├── shared/
└── config/
```

---

# Módulos de negócio

## identity

Responsável pela identidade dos usuários e pela comprovação dos aplicativos clientes.

Inclui:

- autenticação institucional;
- integração com Firebase Authentication;
- comprovação do aplicativo por Firebase App Check;
- integração com Microsoft;
- provisionamento de usuários;
- dados acadêmicos.

O módulo de identidade representa a identidade institucional do usuário e suas informações acadêmicas.
O pertencimento a Centros Acadêmicos pertence ao módulo `ca`.

Os adaptadores Firebase Auth e App Check ficam em
`src/modules/identity/infrastructure/firebase/`. O módulo privado `jwks.rs`
concentra obtenção de chaves RSA, cache HTTP, rotação e controle de concorrência.
Cada adaptador fixa seu endpoint e mantém uma instância de cache independente;
clones do mesmo adaptador compartilham somente essa instância. O adaptador
Firebase Auth só reutiliza chaves com prazo HTTP explícito; App Check usa fallback
e teto de seis horas. Ambos rejeitam `kid` duplicado e adotam o menor max-age
quando há diretivas repetidas. Claims e erros específicos continuam separados.
O middleware que exige App Check pertence à API global e protege as rotas
autenticadas. A comprovação do aplicativo não concede permissões de
usuário nem cria uma entidade institucional adicional.

A implementação cobre verificação institucional com validade de 120 dias,
provisionamento idempotente de contas incompletas, restauração com Firebase e
conclusão do perfil com apelido, período atual do curso e semestre de ingresso.
A verificação devolve usuário e evidência na mesma resposta; a restauração
recupera a conta sem consultar o Graph ou renovar o prazo. O cliente consulta
`GET /auth/session` antes de sincronizar, inclusive após autenticação Microsoft.
Conta ausente retorna `404 account_not_provisioned`; conta existente sem evidência
vigente retorna `200` com `verification: null`. Ambos exigem verificação, enquanto
recusas e falhas de comunicação mantêm seus diagnósticos próprios.
O perfil pode ser concluído na sessão Microsoft. E-mail e senha são uma forma
opcional de entrada administrada pelo Firebase.
Um nome declarado pode completar uma ausência do Graph no perfil interno, sem
substituir a evidência institucional. O e-mail do Graph é somente uma sugestão
transitória no cadastro (`suggestedEmail`). Na resposta de perfil, `email`
pode ser nulo mesmo quando a conta está ativa. O curso
é exclusivamente institucional: grupo estudantil e curso não vazio são necessários
para confirmar o vínculo. Curso ausente, nulo ou em branco permite entrada limitada,
sem direitos estudantis em nenhum CA; não há preenchimento manual de curso.
Na confirmação de vínculo estudantil, o nome do curso recebido do Graph é registrado como oferta da instituição caso ainda não exista. O catálogo preserva o nome de exibição já cadastrado. Consulte os [Rustdocs do módulo](src/modules/identity/mod.rs) para fluxo, decisões e testes específicos, e o [OpenAPI](../packages/api-contracts/openapi.yaml) para o contrato HTTP.

---

## ca

Responsável pelo gerenciamento dos Centros Acadêmicos e das relações administrativas entre usuários e CAs.

Inclui:

- criação e gerenciamento de CAs;
- informações do CA;
- perfis administrativos;
- cargos;
- permissões;
- associações administrativas entre usuários e CAs.

O modelo utilizado é:

```
Usuário

↓

Perfil administrativo

↓

Centro Acadêmico

↓

Permissões
```

Um usuário não pertence necessariamente a um CA. Um usuário pode possuir diferentes perfis administrativos em diferentes CAs.

---

## contexto_ca

Responsável pelo conceito de contexto ativo do aplicativo.

Inclui:

- CA favorito;
- seleção do CA ativo;
- troca de contexto.

O CA favorito é uma preferência de navegação registrada junto ao perfil em
`app_user.favorite_academic_center_id`. A conta pode ser ativada sem favorito,
inclusive quando a instituição ainda não possui CAs. Se o usuário escolher um
favorito, o serviço aceita um CA ativo da instituição confirmada e grava a escolha
junto com a ativação.

Ele não representa pertencimento a um CA.

Fluxo:

```
Usuário inicia o aplicativo

↓

CA favorito

↓

Contexto ativo

↓

Informações exibidas
```

Durante o uso, o usuário pode alterar o CA ativo para visualizar informações de outros CAs disponíveis.

---

## news

Responsável pelo sistema de notícias.

Inclui:

- visualização de notícias do CA ativo;
- criação de notícias;
- publicação direta;
- proposição;
- homologação;
- compartilhamento entre CAs.

---

## events

Responsável pelo gerenciamento de eventos.

Inclui:

- criação de eventos;
- publicação;
- proposição;
- homologação;
- inscrições;
- controle de vagas.

---

## demands

Responsável pelo sistema de demandas.

Inclui dois contextos principais:

### Demandas institucionais

Relacionadas ao curso e à interação entre estudantes, CA e instituição.

### Demandas do espaço físico do CA

Relacionadas a problemas e necessidades de infraestrutura.

---

## materials

Estudantes com evidência institucional vigente podem consultar materiais e
disciplinas nos CAs ativos da instituição. Para publicar um link externo ou
um PDF, a conta precisa da concessão `Gerenciar materiais` no CA de destino.
A publicação registra a autoria usando o ID interno da conta autenticada.

### Preparar um CA para publicar

Cadastre disciplinas da grade atendida pelo CA e conceda a capacidade de
publicação à conta da gestão. Nos CAs com cargos, atribua a permissão
`materials:manage` em um cargo da gestão ativa. A concessão específica abaixo
continua disponível para CAs configurados antes da integração dos cargos.
As disciplinas ainda são cadastradas no PostgreSQL enquanto os fluxos
administrativos gerais das #52, #117 e #118 são integrados.
No `psql`, use UUIDs de CAs, disciplinas e contas da instalação:

```sql
INSERT INTO academic_center_discipline (ca_id, id, name)
VALUES (:'ca_id', :'discipline_id', 'Cálculo I')
ON CONFLICT DO NOTHING;

INSERT INTO academic_center_material_publisher (ca_id, account_id)
VALUES (:'ca_id', :'account_id')
ON CONFLICT DO NOTHING;
```

A remoção da concessão específica revoga a publicação se a conta não tiver
um cargo vigente com essa permissão nem autorização de autoria legada. O app
mostra o botão conforme a capacidade retornada para a conta e o CA.

Qualquer uma dessas concessões permite alterar a disciplina de um material
publicado para outra do catálogo desse CA. O vínculo atual muda sem alterar
o conteúdo nem a chave usada para reconhecer o pedido original de publicação.

### Armazenar e recuperar PDFs

O Compose inicializa o volume privado `materials_data` com o UID e o GID
configurados para o backend. Ao mudar `BACKEND_UID` ou `BACKEND_GID` em uma
instalação com volume existente, ajuste a propriedade dos arquivos desse volume.
Fora do Compose, configure `MATERIALS_STORAGE_DIR` com um diretório persistente e privado.
Com a variável ausente, o servidor segue aceitando links. Instâncias que
compartilham o PostgreSQL precisam usar o mesmo armazenamento de PDFs.

O limite de 10 MiB é inclusivo. A validação confere o tipo enviado, a extensão
e a estrutura básica do PDF. Os bytes são gravados antes dos metadados, e
o download passa pela autorização da API. Reenvie a mesma chave
`Idempotency-Key` quando repetir a mesma publicação. Para backup, preserve o
volume e o PostgreSQL. Uma interrupção entre a gravação do PDF e a confirmação
no banco pode deixar objetos sem referência. Uma manutenção de storage deve
comparar os hashes do diretório de cada CA com `study_material.file_sha256`
com as publicações suspensas.

Os endpoints e erros estão no [OpenAPI](../packages/api-contracts/openapi.yaml).
Para executar os cenários de materiais habilitados no backend:

```bash
export FIREBASE_PROJECT_ID='capp-a331b'
cargo test --test bdd --locked -- --tags '@material_publication'
cargo test --test bdd --locked -- --tags '@material_viewing'
cargo test --test bdd --locked -- --tags '@material_organization'
```

A publicação executa 14 casos de links e PDFs. Visualização executa 8 casos e
organização executa 16. As suítes usam PostgreSQL isolado por cenário. As
consultas e alterações de disciplina usam o router real e JWTs sintéticos.

O [guia mobile](../mobile/README.md#testes-gherkin) descreve como iniciar a
fixture local e executar as mesmas features pela interface.

---

## faq

Responsável pela base de conhecimento.

Inclui:

- cadastro de perguntas frequentes;
- consulta;
- suporte futuro a chatbot.

---

## elections

Responsável pelo sistema eleitoral.

As consultas do quadro, do checkpoint e do próprio recibo passam pelos serviços
de aplicação e usam a porta `ElectionBoardReader`, implementada por `PgDatabase`.
A exportação entrega o JSON em partes e usa uma única leitura consistente.
As consultas JSON com resposta única e as rotas eleitorais protegidas têm
prazo de 15 segundos no roteamento. Ao esgotar o prazo, a API retorna o
envelope JSON `service_unavailable` com HTTP 503. A exportação em partes
fica em uma rota separada.
A tabela `election` concentra o CA, o período vigente, a política de cadastro
e o estado da eleição. A publicação associa a ela um quadro com o manifesto
imutável e a ordem das chapas derivada dele. A comissão, as chapas e o servidor
têm uma única designação em `election_authority`. Cada contribuição referencia
uma autoridade da mesma eleição, e o resultado definitivo fica imutável.

O executável inicia o relógio eleitoral quando há uma chave de assinatura.
A tarefa encerra pleitos vencidos e envia as contribuições pendentes do
servidor usando o mesmo `PgDatabase` das requisições.

O serviço de aceite valida a cédula e multiplica suas cifras pelo acumulador
vigente na ordem do manifesto. Com a eleição bloqueada, a transação grava a
cédula e o recibo em uma linha de `election_vote` e atualiza o acumulador, a
contagem e o hash da última entrada em `election_board`. Um reenvio do mesmo
voto recupera o recibo já gravado. Na apuração, as evidências públicas permitem
recalcular o agregado para verificar o publicado.

A configuração do CA contém os cursos que ele representa em
`academic_center_course`, com os nomes da evidência do diretório. Cadastro e novo voto revalidam o vínculo com
um desses cursos dentro da transação eleitoral.

`GET /elections/{id}/registration/me` informa se a eleição exige cadastro e
consulta a situação da própria conta. Quando exigido, `PUT` no mesmo endereço
valida a prova de posse da chave antes da abertura. O primeiro voto deve usar
essa chave. Nas demais eleições, a primeira cédula aceita vincula a chave à
participação. O voto usa o UUID da conta autenticada, e a chave
privada permanece no dispositivo.

### Enviar e conferir um voto pelo Android

O backend lê a chave de assinatura do servidor em `ELECTION_SIGNING_KEY_FILE`.
Use um arquivo privado PEM PKCS#8 cuja chave pública corresponde à publicada
no manifesto. Para executar o backend pelo Compose, defina essa variável com
o caminho do arquivo no host e monte a chave usando o complemento eleitoral:

```sh
docker compose -f compose.yaml -f compose.elections.yaml --profile backend up -d --build --wait
```

Com a sessão Firebase ativa, configure o endereço HTTPS do backend no app.
Obtenha da comissão o hash do manifesto oficial. Quando a eleição exige
cadastro, a preparação do voto usa a chave cadastrada antes da abertura.
Nas demais, o app cria a chave quando o eleitor confirma o primeiro voto.

```dart
final session = await dependencies.secretVoting.open(
  electionId,
  trustedManifestHash: manifestHash,
);
final vote = await session.savedVote() ?? await session.prepare(optionId);
final accepted = await session.submit(vote);
final included = await session.isIncluded(accepted);
```

`prepare` cifra a escolha no dispositivo e guarda a cédula assinada.
`POST /elections/{id}/ballots` devolve o registro e o recibo com HTTP 201.
O corpo leva o hash do manifesto, a chave pública, as cifras e a assinatura.
O backend reconstrói a mensagem assinada com a eleição da rota e a conta
autenticada. Reenviar uma cédula de mesmo hash recupera os documentos emitidos
com HTTP 200. Uma cédula de hash diferente da mesma conta recebe HTTP 409.
O cliente confere as assinaturas e consulta o quadro público para verificar a
inclusão. Somente a cédula cifrada chega ao servidor.

O quadro informa as datas registradas na eleição. Reagendamento e
cancelamento são tratados na #132. A assinatura e a validação
das cifras comprovam a autoria e a estrutura da mensagem. A validade de uma
única escolha por cédula depende do cliente neste protocolo (ver #383).

O banco confirma participação, registro, recibo e produto das cifras numa
transação. Nova tentativa da mesma operação recupera o recibo já emitido.
O índice começa em 1 e o primeiro registro aponta para o hash do manifesto.
O aplicativo pode recuperar o recibo em `GET /elections/{id}/receipts/me`
com os tokens Firebase e App Check da sessão, inclusive após o encerramento.
Ao encerrar, o backend assina o termo com a contagem e a cabeça finais, além
do agregado que as autoridades usarão na apuração.

Cada eleitor ou autoridade pode guardar uma evidência em seu próprio dispositivo.
Use a URL HTTPS da instalação e o UUID do manifesto na variável `BOARD`.
No exemplo, `servidor.spki` contém a chave pública de confiança em DER/SPKI
codificada em base64url, obtida da comissão por um canal independente.
Na raiz do repositório, com OpenSSL e as dependências de
`packages/api-contracts/requirements-ci.txt`, execute:

```sh
curl --fail "$BOARD/checkpoint" --output recibo-anterior.json
# Em uma consulta posterior, baixe o quadro da mesma eleição.
curl --fail "$BOARD" --output quadro.json
python packages/api-contracts/scripts/audit_election_board.py \
  --snapshot quadro.json --trusted-key servidor.spki \
  --checkpoint observacao-local.json --receipt recibo-anterior.json
```

`BOARD` termina em `/elections/{id}/board`. O checkpoint público é o último
recibo assinado, ou o manifesto antes do primeiro voto. Para comparar a inclusão
de um voto, conserve seu recibo original. Um recibo no índice 5 permite conferir
o histórico até 5. Comparar esse recibo com um quadro de oito entradas deixa as
três últimas sem confirmação externa. A primeira execução do auditor sem
observação anterior guarda uma referência local para as próximas comparações.

Inclui:

- comissão eleitoral;
- configuração de eleições;
- chapas;
- candidatos;
- votação;
- apuração;
- criação de nova gestão.

---

## governance

Responsável pelas funcionalidades de transparência e participação.

Inclui:

- histórico de gestões;
- prestação de contas;
- consultas estudantis;
- mecanismos de governança.

---

## mentorship

Responsável pelo programa de apadrinhamento.

Inclui:

- participantes;
- padrinhos;
- afilhados;
- pareamentos;
- critérios de matching;
- execuções e sugestões de matching;
- segredos de matching, guardados cifrados.

O esquema PostgreSQL está na migration `20261129120000_create_mentorship_tables.sql`
(seção 11 do [modelo relacional](../MODELO_ENTIDADE_RELACIONAMENTO.md)), com a
`academic_enrollment` mínima e a FK de `enrollment_id` em
`20261130120000_create_academic_enrollment.sql`, e o domínio Rust em
`src/modules/mentorship/domain`. A configuração do programa (§ 9.4 e § 9.6 do
relatório), a inscrição e o gerenciamento de participantes (§ 9.1) e o pareamento
manual (§ 9.2) têm casos de uso, repositório PostgreSQL e rotas HTTP. Critérios,
execuções e segredos de matching seguem apenas como domínio e esquema, sem API.
As regras de configuração, inscrição e pareamento manual de
`features/apadrinhamento.feature` rodam contra o PostgreSQL real.

### Configuração do programa (§ 9.4 e § 9.6)

O gestor do CA define, por programa:

- **estratégia ativa** (`matchingStrategy`): `manual`, `criteria`, `secrets` ou `neural`;
- **padrinhos por calouro** (`mentorsPerMentee`, inteiro ≥ 1);
- **alcance multicurso** (`allowOtherCourses`): se aceita veteranos de cursos não
  representados pelo CA (§ 9.6, Código 51);
- **vigência** (`startsAt` e `endsAt`, esta opcional).

No MVP só `manual` é ativável. As demais estratégias existem no tipo, mas o
serviço as recusa com 422 até haver implementação (matching por critérios,
segredos e rede neural são pós-MVP). A resposta traz `enabledStrategies`, para o
cliente desativar as opções indisponíveis sem duplicar a regra. Isso é uma
decisão de produto a confirmar na revisão.

| Método e caminho | Comportamento |
| --- | --- |
| `POST /ca/{ca_id}/mentorship/programs` | Cria o programa em rascunho (201). |
| `GET /mentorship/programs/{id}/configuration` | Lê configuração e estado. |
| `PUT /mentorship/programs/{id}/configuration` | Substitui a configuração e devolve o efeito da mudança. |
| `POST /mentorship/programs/{id}/open` | Abre um programa em rascunho. |
| `POST /mentorship/programs/{id}/close` | Encerra um programa aberto. |

As rotas ficam no grupo protegido por App Check e exigem conta autenticada.
Recusas usam o envelope `ApiError`: 401 sem credencial, 403 sem permissão, 404
para programa ou CA inexistente, 400 para configuração inválida, 409 para
transição incompatível com o estado e 422 para estratégia não habilitada.
Os contratos JSON (camelCase, campos desconhecidos recusados) estão em
`src/modules/mentorship/api/dto.rs`.

### Inscrição e gerenciamento de participantes (§ 9.1)

O próprio usuário declara o papel (`calouro` ou `veterano`) ao se inscrever; o
servidor só valida a elegibilidade (verificação estudantil válida na instituição
do CA e, para o veterano, curso dentro do alcance do programa, § 9.6).

| Método e caminho | Quem | Comportamento |
| --- | --- | --- |
| `GET /ca/{ca_id}/mentorship/programs/open` | Estudante verificado | Programas do CA que aceitam inscrição agora (`{ "programs": [...] }`). |
| `POST /mentorship/programs/{id}/participants` | Estudante verificado | Corpo `{ "role": "calouro" \| "veterano" }`; 201 com a inscrição e `Location: .../participants/me`. |
| `GET /mentorship/programs/{id}/participants/me` | Inscrito | Própria inscrição, de qualquer situação; 404 `participant_not_found` se não inscrito. |
| `DELETE /mentorship/programs/{id}/participants/me` | Inscrito | Sai do programa; 200 com a inscrição inativa. |
| `GET /mentorship/programs/{id}/participants?role=&status=` | Gestor | Lista participantes (`{ "participants": [...] }`, com `displayName` e `courseName`). |
| `DELETE /mentorship/programs/{id}/participants/{participant_id}` | Gestor | Retira um participante; 200 com a inscrição inativa. |

Recusas, todas no envelope `ApiError`:

- 403 `mentorship_not_eligible` com `details.reason` `not_verified_student` ou
  `course_not_allowed`, para a interface orientar o usuário;
- 403 `mentorship_forbidden` quando uma rota de gestão é chamada por quem não
  pode gerir o programa;
- 404 `mentorship_not_found` (programa) e `participant_not_found`;
- 409 `already_enrolled` (inclusive após sair: a unicidade é por programa e
  usuário), `enrollment_closed` (programa em rascunho, encerrado ou fora da
  vigência) e `invalid_participant_state` (saída de quem já está inativo);
- 400 `invalid_enrollment` (papel desconhecido, ausente ou campo extra no corpo)
  e `invalid_participant_filter` (filtro ou valor desconhecido na consulta).

Limitações do MVP: o papel não pode ser corrigido depois da inscrição (o banco o
torna imutável); sair ou ser removido só desativa o participante e não encerra
vínculos vigentes, que continuam vigentes até existir o encerramento de vínculos
(fora do escopo do pareamento manual, § 9.2);
`include_other_courses_in_quiz` fica `false`, pois pertence ao quiz (§ 9.7).

Organização do módulo:

- `domain/rules/participation.rs`: `ParticipationPolicy`, derivada do programa
  e usada tanto no pareamento manual quanto no filtro de candidatos das
  estratégias automáticas, para a regra não divergir. Padrinho e afilhado não
  precisam ser do mesmo curso; o curso só importa na inscrição do veterano
  (`can_enroll_mentor`).
- `domain/entities/program.rs`: `draft`, `open`, `close`, `reconfigure` e
  `configuration_snapshot`, a fotografia gravada em
  `matching_run.configuration_snapshot` para que mudanças futuras não reescrevam
  execuções passadas.
- `application`: comandos, consultas, erros tipados, os serviços
  `ProgramConfigurationService`, `ParticipantEnrollmentService` e
  `ManualPairingService` e as portas `MentorshipProgramRepository`,
  `MentorshipParticipantRepository`, `MentorshipMatchRepository`,
  `OpenProgramCatalog`, `MentorshipAuthorization` e `ParticipantCourseLookup`.
- `infrastructure`: repositórios `sqlx` sobre `mentorship_program`,
  `mentorship_participant` e `mentorship_match`. Alterações em programa existente leem com
  `SELECT ... FOR UPDATE`, de modo que configuração, abertura, encerramento e
  confirmação de vínculos não corram entre si. A inscrição lê o programa com
  `SELECT ... FOR SHARE`: serializa contra a reconfiguração (que usa
  `FOR UPDATE`) sem serializar inscrições entre si; a corrida entre duas
  inscrições do mesmo usuário é decidida por `uk_mentorship_participant_program_user`
  e vira `already_enrolled`.

**Mudanças não retroagem.** Com o programa aberto, reconfigurar vale para novas
inscrições e novos vínculos:

- reduzir `mentorsPerMentee` não encerra vínculos vigentes; só limita os novos;
- desligar `allowOtherCourses` não remove participantes; veteranos já inscritos
  com a preferência de outros cursos ficam marcados como incompatíveis;
- trocar a estratégia não altera execuções já criadas.

O `PUT` devolve `effect` (`strategyChanged`, `mentorsPerMenteeReduced`,
`otherCoursesDisabled` e `requiresExistingReview`) para o gestor revisar o que
já existe. Programa encerrado não pode ser reconfigurado.

A configuração, os participantes e o pareamento consultam a permissão
`mentorship:manage` nos cargos vigentes do CA. A lista de programas usa
a mesma rota do cadastro com o método GET.

**Limitação provisória**
- **Curso do participante.** `academic_enrollment` existe só na forma mínima
  (`course_name`, sem a tabela `course`, `academic_status` nem vigência) e ainda
  não há `represented_course`. Em `infrastructure/course_lookup.rs`, os cursos
  representados vêm de `academic_center_course` do CA do programa e o curso do
  participante vem de `institutional_verification.course_name`, aceito só com
  verificação estudantil confirmada, não vencida, da instituição do CA e com
  usuário não inativo. A inscrição faz upsert idempotente em
  `academic_enrollment` (por `(user_id, institution_id, course_name)`) a partir
  dessa verificação e do `institution_entry_semester` do usuário, e grava o `id`
  em `mentorship_participant.enrollment_id`. Trocar `course_name` por
  `course_id` é uma migration futura mais uma nova implementação de
  `ParticipantCourseLookup`; `ParticipationPolicy` não muda.

Testes e rastreabilidade:

- unidade (`cargo test --lib`): `ParticipationPolicy`, reconfiguração, estratégia
  não suportada, limites de `mentors_per_mentee` e o
  `ParticipantEnrollmentService` (papel, curso, verificação, estado do programa,
  duplicidade, saída e permissão), o `ManualPairingService` (cada motivo de
  recusa, permissão e caminho feliz), o mapeamento de erros e os DTOs;
- integração: `tests/integration/repositories/mentorship_program.rs`
  (repositório do programa, inclusive concorrência com `FOR UPDATE`),
  `mentorship_participant.rs` (FK de `enrollment_id`, unicidade, upsert de
  matrícula e concorrência de inscrições), `mentorship_pairing.rs` (inserção,
  par repetido, capacidade com confirmações concorrentes, participante inativo e
  listagem) e `tests/integration/http/mentorship.rs` (ciclo de inscrição,
  pareamento e envelopes de erro);
- BDD: regras de configuração e de inscrição em `features/apadrinhamento.feature`
  (estratégia, padrinhos por calouro, alcance entre cursos, permissão, papel,
  elegibilidade, saída, gestão de participantes e pareamento manual), com steps
  em `tests/cucumber/step_definitions/apadrinhamento.rs`.

Demonstração local: `seeds/mentorship_demo.sql` cria um CA da sua conta (e,
com a variável opcional `program_name`, um programa já aberto) e imprime
`MENTORSHIP_CA_ID` e `MENTORSHIP_PROGRAM_ID` para os `--dart-define` do app.

### Pareamento manual (§ 9.2)

A gestão escolhe um veterano e um calouro inscritos no programa e confirma o
vínculo, gravado em `mentorship_match` com `confirmed_by_id` igual ao gestor,
`suggestion_id` nulo e `starts_at` no instante da confirmação. As rotas ficam no
mesmo grupo protegido e exigem a permissão de gestão.

| Método e caminho | Comportamento |
| --- | --- |
| `POST /mentorship/programs/{id}/pairings` | Corpo `{ "mentorId", "menteeId" }` (ids de participantes; campos extras recusados); 201 com o vínculo e `Location` apontando para a listagem de pareamentos do programa. |
| `GET /mentorship/programs/{id}/pairings?status=active\|ended` | Lista os vínculos (`{ "pairings": [...] }`, com nome e curso de padrinho e afilhado), ordenados por início. Sem `status`, traz todos. |

Ordem das conferências: programa inexistente (404 `mentorship_not_found`),
permissão (403 `mentorship_forbidden`), seleção completa, participantes do
programa e regras do vínculo. Recusas, todas no envelope `ApiError`:

- 400 `pairing_selection_incomplete` (falta padrinho ou afilhado),
  `invalid_pairing_request` (corpo malformado, id inválido ou campo extra) e
  `invalid_pairing_filter` (filtro ou valor desconhecido na consulta);
- 404 `participant_not_found`: o padrinho ou o afilhado não está inscrito no
  programa, o que cobre quem nunca se inscreveu;
- 409 `pairing_conflict`, com `details.reason` `program_not_accepting_pairings`
  (rascunho, encerrado ou fora da vigência), `already_paired` (par com vínculo
  vigente), `mentor_capacity_reached` (afilhado já tem `mentorsPerMentee`
  padrinhos vigentes) ou `inactive_participant` (um deles já saiu);
- 422 `invalid_pairing`, com `details.reason` `same_participant` ou
  `role_mismatch` (padrinho precisa ser veterano e afilhado, calouro).

O serviço lê o programa com `SELECT ... FOR SHARE`, serializando contra
reconfiguração e encerramento sem serializar pareamentos entre si. As conferências
existem para explicar a recusa; a autoridade final é `MentorshipMatch::assign`
e, em corrida, o banco: `uk_mentorship_match_active_pair` vira `already_paired` e
o gatilho `validate_mentorship_match` vira `mentor_capacity_reached` ou
`inactive_participant`. Nenhuma violação do banco chega como erro 500.

Fora do escopo: encerrar vínculos, pareamento automático (critérios, segredos e
rede neural) e o próprio participante consultar o seu vínculo.

### Regras impostas pelo banco

O banco impõe as regras que o domínio não consegue garantir sozinho: participantes
e pares do mesmo programa (FKs compostas e gatilhos), padrinho `veterano` e afilhado
`calouro` ativos, limite `mentors_per_mentee` mesmo com transações concorrentes e
um único vínculo ativo por par.

`mentorship_participant.enrollment_id` referencia `academic_enrollment` desde
`20261130120000_create_academic_enrollment.sql` (`ON DELETE RESTRICT`).

Uma chave estrangeira segue adiada porque a tabela de destino ainda não existe;
a coluna já está indexada e uma migration futura `reference_...` deve criar a FK,
como em `20261119143000_reference_event_user_fks.sql`:

- `matching_run.model_id` para `matching_model` (modelo neural, seção 13 do modelo; obrigatório somente na estratégia `neural`).

`weight` (critérios) e `score` (sugestões) usam `double precision`, e não
`numeric`, porque o SQLx do backend não habilita tipos decimais e a escala desses
valores pertence ao algoritmo de matching.

---

## strikes

Responsável pelo gerenciamento de strikes.

Inclui:

- registro de strikes individuais;
- registro de strikes associados a CAs;
- configuração de regras e consequências.

---

# Infraestrutura compartilhada

Localizada em:

```
src/infrastructure/
```

Contém recursos utilizados por múltiplos módulos.

---

## database

Responsável pelo acesso ao PostgreSQL.

O módulo `src/infrastructure/database/` contém `MIGRATOR` e `PgDatabase`.
O `AppState` guarda um único `PgDatabase`, que compartilha o pool entre os
repositórios de identidade e eleições. As portas continuam separadas por
operação e suas implementações ficam na infraestrutura de cada módulo.

---

## microsoft

O adaptador executável está em `src/modules/identity/infrastructure/microsoft/`; o diretório global permanece reservado. Consulta perfil, tenant e participação no grupo de estudantes. Recebe o access token por operação e o grupo a partir do cadastro institucional; não armazena credenciais de usuários.

---

## storage

Responsável pelo armazenamento de arquivos.

Exemplos:

- PDFs;
- documentos;
- imagens.

---

## notifications

Responsável por mecanismos de comunicação.

Exemplos:

- notificações push;
- integrações futuras.

---

# API global

Localizada em:

```
src/api/
```

Responsável por:

- registro de rotas;
- middleware;
- respostas padronizadas.

---

# Shared

Localizada em:

```
src/shared/
```

Contém código compartilhado entre módulos.

Exemplos:

- erros comuns;
- tipos reutilizados;
- paginação;
- utilidades genéricas.

---

# Firebase App Check

As rotas autenticadas exigem `X-Firebase-AppCheck`, além de `Authorization: Bearer`.
O adaptador está em `src/modules/identity/infrastructure/firebase/app_check.rs`,
consumido pelo middleware global de `src/api/app_check.rs`.
GET/HEAD `/health`, `/ready` e as duas leituras do quadro eleitoral são públicos.
O middleware valida assinatura RS256,
`typ=JWT`, emissor e audiência do número do projeto, expiração, emissão e App ID
permitido. A lista de apps é obrigatória; não há modo de aceitação sem atestado.
Tokens ausentes/recusados retornam 403 (`app_check_required`/`app_check_invalid`);
indisponibilidade das chaves retorna 503 (`app_check_unavailable`). O cache de
chaves é compartilhado, respeita o provedor e dura no máximo seis horas.

A verificação Rust usa chaves públicas e não precisa de conta de serviço. Ela
não autentica usuários, não concede permissões e não consome tokens de uso único.
O Console é usado para cadastrar provedores e tokens de depuração. A fiscalização
em Firebase Authentication e outros produtos Firebase é configurada separadamente:
ela não substitui este middleware do backend personalizado. Veja a
[configuração do app](../mobile/README.md#firebase-app-check) e a
[validação oficial para backends personalizados](https://firebase.google.com/docs/app-check/custom-resource-backend).

# Configuração

O executável lê `DATABASE_URL`, `FIREBASE_PROJECT_ID`, `FIREBASE_PROJECT_NUMBER`,
`FIREBASE_APP_CHECK_APP_IDS`, `BACKEND_TLS_CERT_FILE`, `BACKEND_TLS_KEY_FILE`
e `RUST_LOG` do ambiente.
O módulo `src/config/` está reservado para centralizar essa configuração no futuro.
O backend também procura um `.env` no diretório de execução e seus ancestrais
por dotenvy, preservando variáveis já exportadas.

O [Compose](../compose.yaml) utiliza os valores abaixo e permite personalizá-los
no arquivo `.env` da raiz do monorepo. As variáveis já definidas no terminal têm
precedência sobre esse arquivo.

| Variável | Padrão local | Uso |
|---|---|---|
| `POSTGRES_DB` | `capp` | Nome do banco criado na inicialização do PostgreSQL. |
| `POSTGRES_USER` | `capp` | Usuário inicial do PostgreSQL. |
| `POSTGRES_PASSWORD` | `capp` | Senha local do usuário inicial. |
| `BACKEND_PORT` | `8443` | Porta HTTPS publicada no host pelo Compose. |
| `CAPP_HTTPS_BIND` | `127.0.0.1` | Interface do host em que o Compose publica a porta HTTPS. |
| `BACKEND_TLS_CERT_FILE` | `./.tls/backend.crt` no Compose | PEM do certificado do servidor, seguido pelos intermediários quando houver. |
| `BACKEND_TLS_KEY_FILE` | `./.tls/backend.key` no Compose | PEM da chave privada que corresponde ao certificado. |
| `BACKEND_TLS_HEALTH_HOST` | `localhost` | DNS do certificado usado pelo healthcheck. |
| `BACKEND_TLS_HEALTH_CA_FILE` | Certificado do servidor no Compose | PEM da âncora para a sondagem, configurável para um certificado emitido por CA. |
| `BACKEND_UID` / `BACKEND_GID` | `1000` / `1000` | Usuário e grupo do container para ler os PEMs e inicializar o volume de materiais. |
| `RUST_LOG` | `info` | Filtro dos eventos de diagnóstico do backend. |
| `FIREBASE_PROJECT_NUMBER` | Obrigatória no servidor | Número público do projeto, usado no emissor e audiência do App Check; não é o project ID. |
| `FIREBASE_APP_CHECK_APP_IDS` | Obrigatória no servidor | App IDs Firebase permitidos, separados por vírgula e pertencentes ao número do projeto. O exemplo contém o app Android deste checkout. |
| `FIREBASE_PROJECT_ID` | Sem padrão válido | Obrigatória para o backend e os runners BDD; define audiência e emissor esperados nos ID tokens. O valor de `.env.example` é um placeholder. |

Os valores de usuário e senha acima destinam-se ao ambiente local de desenvolvimento.
Para personalizá-los, na primeira configuração e somente se ainda não existir
um `.env`, copie o exemplo a partir da raiz:

```bash
cp .env.example .env
```

Edite os valores necessários. O arquivo `.env` é ignorado pelo Git; mantenha o
[`.env.example`](../.env.example) como referência compartilhada.
O Compose pode receber os valores pelo ambiente sem `.env`. Subir somente o PostgreSQL dispensa `FIREBASE_PROJECT_ID`. Para iniciar o backend, defina um ID não vazio e sem espaços: quando ausente, o Compose repassa uma string vazia e o próprio backend encerra com erro de configuração. `docker compose config` valida o Compose, mas não a existência do projeto Firebase nem essa exigência da aplicação. O ID identifica o projeto; tokens, senhas e chaves privadas são credenciais distintas e não devem ser versionados.

Dentro da rede do Compose, o backend recebe uma `DATABASE_URL` construída com
usuário, senha e banco configurados, usando o endereço `postgres:5432`.
Na execução com Cargo no host, forneça uma URL para uma instância PostgreSQL
acessível ao processo. O PostgreSQL deste Compose fica na rede dos containers.

`BACKEND_PORT` altera o mapeamento no host. O binário Rust serve HTTPS em
`0.0.0.0:3000` nos dois modos de execução e exige os caminhos de ambos os PEMs.
A configuração TLS fica em [`src/infrastructure/tls.rs`](src/infrastructure/tls.rs)
e é carregada antes de abrir a porta, fora do estado e dos handlers da API.

---

# Banco de dados

O ambiente local usa PostgreSQL 17 Alpine. Na primeira inicialização de um volume
vazio, a imagem cria o usuário e o banco definidos pelas variáveis `POSTGRES_*`.
Os dados ficam no volume nomeado `postgres_data` do Compose e são reutilizados
nas próximas execuções.

Alterar essas variáveis no `.env` não modifica usuários, senhas ou bancos já
existentes no volume. Esse comportamento de inicialização é descrito na
[documentação da imagem PostgreSQL](https://hub.docker.com/_/postgres).

## Migrations

O versionamento do esquema usa o SQLx. Os arquivos SQL ficam em `migrations/`
e são incorporados ao binário pelo `MIGRATOR` de
[`src/infrastructure/database/mod.rs`](src/infrastructure/database/mod.rs).
O servidor aplica as versões pendentes após conectar ao PostgreSQL e antes de
abrir a porta HTTP. Uma falha de validação ou aplicação encerra a inicialização
com erro; a API não começa a atender com migrations pendentes por essa falha.

O SQLx mantém o histórico e os checksums na tabela `_sqlx_migrations` e coordena
execuções concorrentes com seu lock de migrations. O usuário da conexão precisa
poder criar essa tabela e executar as alterações SQL previstas. O banco deve
existir previamente; no ambiente local, o Compose cuida de sua criação.

As migrations atuais criam:

- `catalog_status`: enum PostgreSQL com `active` e `inactive`;
- `institution`: cadastro com tenant Microsoft único e grupo de estudantes;
- `institutional_verification`: última evidência por UID Firebase, com resultado, configuração verificada e validade;
- tipos e tabelas do apadrinhamento (`mentorship_program`, `mentorship_participant`, `matching_criterion`, `matching_secret`, `matching_run`, `matching_suggestion` e `mentorship_match`), descritos na seção [mentorship](#mentorship).

Elas não inserem a UnB nem qualquer outra instituição automaticamente. Para autenticação real, cadastre uma instituição com tenant e grupo corretos antes do login. O enum `status` representa disponibilidade no catálogo; o serviço atual não o usa como filtro de autorização. Os componentes do [modelo relacional proposto](../MODELO_ENTIDADE_RELACIONAMENTO.md) não citados acima, como quizzes, `mentor_endorsement` e `matching_model`, ainda não são criados por essas migrations.

### Criar uma migration quando houver uma alteração de esquema

Instale a CLI na versão usada atualmente pelo projeto. Ela é uma ferramenta
opcional de desenvolvimento: o servidor e os testes aplicam migrations sem
precisar dela.

```bash
cargo install sqlx-cli --version 0.8.6 --locked --no-default-features --features rustls,postgres
```

Quando houver uma mudança real para versionar, execute no diretório `backend`,
substituindo `descricao_da_alteracao` por um nome curto em inglês e `snake_case`:

```bash
sqlx migrate add descricao_da_alteracao
```

Edite o arquivo gerado em `migrations/<timestamp>_<descricao>.sql` com a alteração
necessária e versione-o junto da implementação correspondente. O projeto usa
migrations simples, aplicadas em ordem de versão. Preserve o nome e o conteúdo
das migrations já integradas à `main` ou aplicadas em um banco compartilhado.
Corrija essas versões com uma nova migration.

Migrations exclusivas de uma branch podem ser consolidadas enquanto forem
usadas apenas em bancos descartáveis. Para testar a consolidação, use um banco
novo. O SQLx confere os checksums e as versões já registradas nas instalações
locais.

### Aplicar e consultar versões

Iniciar o backend com Cargo ou Compose já aplica as migrations pendentes.
Para atualizar um banco da `main` em `6f301da`, use essa inicialização.
O servidor reconhece o checksum original de `20261111210000` e aplica
`20261207000000` para registrar o CA favorito. A CLI usa somente os arquivos
atuais em `migrations/`, portanto não reconhece essa variante histórica.

Para usar a CLI sem iniciar a API, mantenha o PostgreSQL disponível e execute no
diretório `backend`, usando os valores locais padrão:

```bash
DATABASE_URL='postgres://capp:capp@localhost:5432/capp' sqlx migrate run
DATABASE_URL='postgres://capp:capp@localhost:5432/capp' sqlx migrate info
```

Ajuste a URL se personalizou o ambiente. Reexecutar aplica somente as versões
pendentes e valida as já registradas. Consulte o
[`Migrator` do SQLx](https://docs.rs/sqlx/0.8.6/sqlx/migrate/struct.Migrator.html)
e a [documentação da CLI](https://github.com/launchbadge/sqlx/blob/v0.8.6/sqlx-cli/README.md)
para detalhes dos comandos e da validação.

### Compilação, Docker e testes

O `build.rs` instrui o Cargo a observar `migrations/`, incluindo arquivos novos.
Assim, um próximo `cargo build`, `cargo run` ou `cargo test` recompila o conteúdo
embutido quando esse diretório muda. O binário em execução continua usando as
migrations de sua compilação; reinicie-o com a versão recompilada.
Esse acompanhamento segue a
[orientação do SQLx para Rust stable](https://docs.rs/sqlx/0.8.6/sqlx/macro.migrate.html).

O Dockerfile copia `build.rs` e `migrations/` para o estágio de compilação. As migrations ficam embutidas no binário copiado para a imagem final. Após adicionar uma migration, execute novamente `docker compose --profile backend up -d --build --wait` na raiz do monorepo para reconstruir e iniciar a versão atualizada.

Os alvos BDD usam o mesmo `MIGRATOR` para preparar sua base-modelo antes da fixture.
A aplicação das migrations nos testes fica restrita aos containers descartáveis
criados pelas suítes. Para validar uma nova migration, execute os testes do backend
conforme a [seção BDD](#bdd).

---

# Desenvolvimento

## Pré-requisitos

- Docker com daemon acessível, `docker compose` e Buildx/BuildKit disponíveis para construir a imagem com caches de compilação.
- Acesso à internet na primeira execução para obter imagens e dependências.
- Porta local `8443` livre para o Compose ou `3000` para execução com Cargo.
- Para executar o backend ou os testes fora do container, Rust e Cargo da
  toolchain `stable`, instalados via `rustup`.
- Python 3 e OpenSSL 3 para gerar os PEMs e `curl` para as verificações HTTPS.

No Windows, execute os comandos do backend no WSL 2 com acesso ao Docker.
No Linux, use o terminal do próprio sistema. Não é necessário instalar PostgreSQL
no host; para executar toda a aplicação pelo Compose, o Rust é fornecido pela imagem.

## PostgreSQL e backend pelo Compose

Gere os PEMs e configure o ambiente seguindo o [roteiro HTTPS](../deploy/https/README.md).
Na raiz do monorepo, valide a configuração e inicie os serviços.

```bash
docker compose --profile backend config --quiet
docker compose --profile backend up -d --build --wait
```

O perfil `backend` inclui a API, enquanto o PostgreSQL participa do ambiente por
padrão. O Compose aguarda o healthcheck do banco antes de iniciar o backend e
fornece sua `DATABASE_URL` automaticamente. Com `--wait`, o comando também aguarda o backend ficar saudável: seu healthcheck consulta `/ready` por HTTPS dentro do container. A sondagem valida a confiança e o nome do certificado e verifica a conexão com PostgreSQL.

Acompanhe o estado dos serviços e os logs:

```bash
docker compose --profile backend ps
docker compose logs -f backend
```

O estágio de build executa `cargo build --release --locked --bin backend`. A primeira construção pode demorar; as seguintes reutilizam caches BuildKit de dependências e compilação. A imagem final contém o binário, as raízes públicas do sistema e `curl` para a sondagem. Os PEMs do servidor entram no container por montagens somente leitura. O processo executa o binário como usuário sem privilégios e aplica migrations antes de abrir a porta HTTPS.

O healthcheck roda a cada dez segundos, limita a requisição a três segundos e permite cinco falhas consecutivas depois de uma tolerância inicial de vinte segundos. Ele não testa Firebase ou Microsoft Graph, nem exige uma instituição cadastrada. Marcar o container como `unhealthy` não o reinicia automaticamente.

`Ctrl+C` encerra apenas o acompanhamento dos logs. Após alterar o código ou as migrations, execute novamente o comando com `--build --wait`, pois não há montagem dos fontes como volume nem recompilação na inicialização do container.

## Backend com Cargo e PostgreSQL local

Gere os PEMs pelo [roteiro HTTPS](../deploy/https/README.md). Configure um
PostgreSQL acessível no host e defina `DATABASE_URL` com o endereço dele. O
binário procura o `.env` da raiz por dotenvy, preservando valores exportados.
Confira nele o projeto Firebase, o número do projeto e a lista de App IDs.

Na raiz, informe os caminhos dos PEMs antes de entrar no diretório do backend.

```bash
export BACKEND_TLS_CERT_FILE="$PWD/.tls/backend.crt"
export BACKEND_TLS_KEY_FILE="$PWD/.tls/backend.key"
cd backend
cargo run --locked
```

A API atende em `https://localhost:3000` usando o certificado da demonstração.
Use `Ctrl+C` no terminal para encerrar o backend.

## Verificar a comunicação

Com a API em execução, use outro terminal. Estes endereços consideram a porta
padrão do Compose. Execute na raiz do repositório e ajuste a porta e
o caminho do certificado conforme o ambiente.

```bash
curl -i --cacert .tls/backend.crt https://localhost:8443/health
curl -i --cacert .tls/backend.crt https://localhost:8443/ready
```

`/health` retorna HTTP 200 quando a API responde. `/ready` executa uma consulta
no PostgreSQL e retorna HTTP 200 no sucesso ou HTTP 503 em erro ou timeout.

Para consultar o banco diretamente, na raiz do monorepo:

```bash
docker compose exec postgres sh -c 'psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" -c "SELECT 1;"'
```

Esse comando usa o `psql` do container e as configurações fornecidas ao serviço.

## Encerrar o ambiente e executar testes

Na raiz, para parar e remover os containers mantendo o volume com os dados:

```bash
docker compose --profile backend down
```

Para executar os testes, no diretório `backend`, forneça o projeto usado pela suíte:

```bash
export FIREBASE_PROJECT_ID='seu-project-id'
cargo test --all-features --locked --no-fail-fast
```

As suítes BDD criam seus próprios containers e não precisam que o ambiente Compose
esteja iniciado. Consulte a [seção BDD](#bdd) para executar cada suíte separadamente.

---

# Implantação

## Escopo da milestone 1

Para a fundação do projeto, o ambiente controlado é o ambiente local de
desenvolvimento, com a API Rust e o PostgreSQL. O Compose versiona a definição
dos serviços, e a [configuração](#configuração) documenta as variáveis utilizadas.
A execução local da API e do PostgreSQL já foi confirmada pelo mantenedor.

Esse escopo atende à infraestrutura inicial da
[issue #27](https://github.com/Henrique-zoo/CApp/issues/27), sem exigir uma VM
dedicada ou hospedagem pública. A execução das funcionalidades do aplicativo
será validada conforme elas forem implementadas nas entregas seguintes.

## Disponibilizar e atualizar a versão local

1. Confira os [pré-requisitos](#pré-requisitos) e a [configuração](#configuração).
2. Com o código da versão desejada no checkout, siga a
   [execução pelo Compose](#postgresql-e-backend-pelo-compose). Use novamente
   `docker compose --profile backend up -d --build --wait` após alterações para
   reconstruir a imagem e iniciar a versão atualizada. Como alternativa, siga
   a [execução com Cargo](#backend-com-cargo-e-postgresql-local),
   encerrando o processo anterior antes de iniciar o novo.
3. Aguarde a inicialização e [verifique a comunicação](#verificar-a-comunicação)
   com `/health` e `/ready`. As [migrations](#migrations) pendentes são aplicadas
   pelo backend antes de abrir a porta HTTPS.
4. Ao terminar, siga o [encerramento do ambiente](#encerrar-o-ambiente-e-executar-testes),
   que preserva o volume do banco para a próxima execução.

## Hospedagem externa

A implantação em servidor externo ainda não foi realizada. Ela será definida
quando uma entrega precisar de acesso remoto ou operação contínua. Nessa etapa,
este guia deverá registrar o destino escolhido, a configuração de acesso e
segredos, a persistência dos dados e os comandos de publicação e atualização.
A imagem já executa um binário compilado em modo release. O Compose continua destinado ao ambiente local; a configuração de operação no ambiente hospedado será definida junto dessa implantação.

---

# Organização dos testes

Os testes unitários ficam junto à implementação, em `src/`. Os runners Cucumber são declarados no `Cargo.toml`; os testes de integração usam o alvo `integration`, descoberto automaticamente pelo Cargo em `tests/integration/main.rs`:

```text
tests/
├── cucumber/
│   ├── bdd.rs
│   ├── bdd_infrastructure.rs
│   ├── scenario_filters.rs
│   ├── support/
│   ├── step_definitions/
│   ├── infrastructure_steps/
│   ├── features/
│   └── fixtures/api_bdd.sql
├── integration/
│   ├── main.rs
│   ├── repositories/
│   ├── http/
│   └── support/mod.rs
└── fixtures/
```

Cucumber mantém seu World, hooks, steps, fixtures SQL e cenários técnicos juntos. `integration/` contém verificações diretas de PostgreSQL e HTTP, sem runner Gherkin. Fixtures utilizadas por mais de uma suíte ficam em `tests/fixtures/`. As features funcionais compartilhadas com o mobile continuam em `features/` na raiz do monorepo.

Os alvos `bdd`, `bdd_infrastructure` e `scenario_filters` são separados de `integration`, que permite filtrar os testes por módulo.

Para acrescentar testes de outro repositório, crie `tests/integration/repositories/<módulo>.rs` e declare `mod <módulo>;` em `repositories/mod.rs`. Faça o equivalente em `http/` para fluxos HTTP. Não é necessário acrescentar `[[test]]` ao Cargo. O suporte `TestDatabase` centraliza a criação e o descarte de PostgreSQL e a aplicação de migrations; crie uma instância por teste e reutilize seu pool entre os casos. Cada instância permanece isolada das demais, inclusive em execução paralela; o agrupamento no alvo não cria um container global.

## Executar as suítes Rust

No diretório `backend`, execute os testes unitários sem PostgreSQL:

```bash
cargo test --lib --locked
```

Os testes de integração exigem Docker e criam seus próprios bancos descartáveis. A dependência de desenvolvimento habilita `test-support` para executar os testes HTTP com provedores locais:

```bash
cargo test --test integration --locked
cargo test --test integration --locked repositories::
cargo test --test integration --locked http::
```

Para executar unitários e integração juntos:

```bash
cargo test --lib --test integration --locked
```

Os detalhes de cobertura, fixtures e filtros por domínio pertencem aos Rustdocs dos módulos e das suítes. Consulte os [Rustdocs de identity](src/modules/identity/mod.rs) e a [entrada dos testes de integração](tests/integration/main.rs). A seção [Documentação Rust](#documentação-rust) explica como gerar a versão navegável.

---

# BDD

O projeto utiliza Behavior Driven Development.

Os arquivos de especificação comportamental ficam no diretório raiz do monorepo:

```
features/
```

Cada funcionalidade possui:

- descrição do comportamento esperado;
- cenários Gherkin;
- implementações de teste específicas para cada cliente.

O backend implementa os testes comportamentais relacionados às regras de negócio e API.

Essas especificações compartilhadas descrevem comportamentos do produto na
linguagem do domínio. O backend implementa seus steps em
`tests/cucumber/step_definitions/`; cada cliente possui sua própria implementação dos
comportamentos aplicáveis ao seu contexto.

Os cenários técnicos que verificam `/ready`, PostgreSQL e o isolamento dos testes
ficam em `tests/cucumber/features/`, com steps exclusivos em `tests/cucumber/infrastructure_steps/`.
Eles validam a infraestrutura do backend e são executados por um alvo separado.

| Alvo Cargo | Cenários | Steps |
|---|---|---|
| `bdd` | `../features/` — comportamentos compartilhados do produto | `tests/cucumber/step_definitions/` |
| `bdd_infrastructure` | `tests/cucumber/features/` — verificações técnicas do backend | `tests/cucumber/infrastructure_steps/` |

O runner exclui automaticamente cenários com `@pending_backend`, considerando
tags na feature, regra ou cenário. Essa exclusão também vale quando filtros
da CLI são informados; `@pending_mobile` não impede a execução no backend.
Remova a tag da plataforma quando sua automação estiver implementada.
A exclusão pode resultar em zero cenários e não comprova cobertura funcional.

Para executar os testes BDD, é necessário ter Rust/Cargo instalados e um daemon
Docker disponível para o usuário atual. Na primeira execução, o Docker precisa conseguir obter a imagem `postgres:17-alpine`.

Os runners exigem `FIREBASE_PROJECT_ID` no ambiente, inclusive para cenários técnicos, porque constroem o mesmo `AppState` com clientes reais. Eles não carregam `.env` automaticamente. Construir os clientes não faz login nem chama os provedores; um cenário que execute autenticação real precisa também de tokens válidos e de dados institucionais em seu banco. O ID do projeto sozinho não autentica os testes.

No diretório `backend`, verifique o Docker e execute os comportamentos do produto:

```bash
export FIREBASE_PROJECT_ID='seu-project-id'
docker info
cargo test --test bdd --locked
```

Para executar os cenários de identidade e acesso isoladamente:

```bash
FIREBASE_PROJECT_ID=capp-test cargo test --test bdd --locked -- --tags @identity
```

Esses cenários assinam tokens de teste e servem JWKS e respostas do Graph
por HTTP local. A API, o PostgreSQL e a consulta de elegibilidade são reais.
O provisionamento, as renovações e as recusas são verificados sem acesso
a contas Microsoft ou Firebase reais.

Para executar todos os cenários técnicos ou somente o de `/ready`:

```bash
cargo test --test bdd_infrastructure --locked
cargo test --test bdd_infrastructure --locked -- --tags @ready
```

Para executar todos os testes com o mesmo comando usado na CI:

```bash
cargo test --all-features --locked --no-fail-fast
```

O Cargo executa os alvos `bdd` e `bdd_infrastructure` uma única vez, além dos
outros testes do backend. `--no-fail-fast` permite executar os demais alvos mesmo
quando um deles falha; o comando continua retornando falha se qualquer alvo
falhar. A opção controla a execução entre alvos, não a estratégia interna dos
cenários do Cucumber.

Os dois alvos reutilizam o código de `tests/cucumber/support/`, mas registram seus steps e
leem seus diretórios de cenários separadamente. Cada execução de um alvo cria um
único container PostgreSQL, reutilizado por todos os cenários daquela suíte, com
porta dinâmica. Executar os dois alvos cria dois containers independentes. A
preparação usa o mesmo `MIGRATOR` do servidor e aplica a fixture
`tests/cucumber/fixtures/api_bdd.sql` a uma base-modelo.
Cenários consultivos compartilham uma cópia dessa base com transações de leitura
por padrão. Cenários que escrevem devem receber a tag `@isolated_database`, na
feature, regra ou cenário, para obter uma base própria clonada do modelo.

Os testes usam o router e o `AppState` reais em memória. Não é necessário iniciar
o servidor HTTP nem o PostgreSQL do Compose; a suíte não lê `DATABASE_URL` e usa
credenciais próprias no container descartável. Os clientes HTTP e o cache de chaves Firebase são compartilhados na suíte; a evidência institucional permanece no banco de cada cenário. O POST de verificação grava uma evidência e exige `@isolated_database` quando executado por um cenário. Os hooks liberam os recursos dos cenários, e o encerramento da suíte remove o container.

Os resultados de cada suíte aparecem na saída do comando, com a quantidade de
cenários e steps executados e os detalhes de eventuais falhas. O Cargo identifica
cada alvo antes de executá-lo, e o Cucumber apresenta o resumo da respectiva suíte.

No GitHub Actions, abra o workflow **Backend CI**, selecione a execução e consulte
**Format, lint, and test → Run tests**. O runner Ubuntu fornece Docker para os
containers criados pelo Testcontainers. O step executa diretamente o comando acima,
preservando seu código de saída para que falhas nos testes reprovem o job. Configure `FIREBASE_PROJECT_ID` em **Settings → Secrets and variables → Actions → Variables** do repositório; o workflow a fornece ao processo com `${{ vars.FIREBASE_PROJECT_ID }}`. Não é necessário gerar um `.env` no runner.

As instruções de organização e escrita dos cenários compartilhados estão na
[seção BDD do README do projeto](../README.md#bdd).

A aprovação dos testes técnicos não representa cobertura dos comportamentos do
produto. Os cenários de autenticação atualmente usam `@pending_backend` e passos pendentes; sua automação é uma entrega separada. O alvo `bdd` pode terminar com zero cenários executados, sem validar autenticação. Compilar a suíte ou aprovar os cenários técnicos não comprova integração real com Firebase/Graph.

---

# Documentação Rust

Os Rustdocs fazem parte da entrega de cada implementação. Devem acompanhar as
alterações de comportamento no mesmo PR, incluindo o código de testes.

- Use `//!` para explicar a responsabilidade de crates e módulos, suas relações
  e o estado atual de implementação. Módulos reservados devem ser identificados
  como tal, sem apresentar funcionalidades futuras como disponíveis.
- Use `///` em tipos, campos, constantes e funções, inclusive itens internos
  relevantes à manutenção. Em implementações de traits, aproveite o contrato do
  trait e documente os detalhes específicos quando necessário.
- Comece com um resumo curto. Explique contratos, invariantes, efeitos colaterais,
  configuração, concorrência e ciclo de vida dos recursos quando forem relevantes.
  Evite repetir a assinatura ou narrar cada linha da implementação.
- Mantenha o texto em português. Use seções `Parâmetros`, `Retorno`, `Erros` e
  `Exemplos` quando acrescentarem informação; use `Panics` para as condições que
  interrompem a execução por panic, separadamente dos erros retornados em `Result`.
  Funções `unsafe`, caso sejam introduzidas, devem explicar suas precondições em
  uma seção `Safety`.
- Prefira links Rustdoc para tipos e funções, como ``[`AppState`]``, e exemplos
  pequenos que compilem. Use `no_run` quando o exemplo depender de serviços
  externos; reserve `ignore` para casos que não possam ser compilados, explicando
  o motivo. Comandos de terminal e Gherkin devem indicar sua linguagem no bloco.

As convenções seguem o [Rustdoc Book](https://doc.rust-lang.org/rustdoc/how-to-write-documentation.html)
e as [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/documentation.html).

No diretório `backend`, gere a documentação da biblioteca, incluindo itens privados:

```bash
RUSTDOCFLAGS="-D warnings" cargo doc --lib --all-features --no-deps --document-private-items --locked
```

O índice fica em `target/doc/backend/index.html`. A visão do módulo de identidade fica em `target/doc/backend/modules/identity/index.html`. A documentação da biblioteca
não inclui os módulos dos testes; para gerar também as suítes externas, usando o
diretório `target/` padrão:

```bash
cargo build --lib --all-features --locked
cargo rustdoc --test bdd --all-features --locked -- --document-private-items -D warnings --extern backend=target/debug/libbackend.rlib
cargo rustdoc --test bdd_infrastructure --all-features --locked -- --document-private-items -D warnings --extern backend=target/debug/libbackend.rlib
cargo rustdoc --test integration --all-features --locked -- --document-private-items -D warnings --extern backend=target/debug/libbackend.rlib
```

O argumento `--extern` fornece a biblioteca do projeto que o Cargo não inclui
automaticamente nesta geração de documentação dos testes. Os índices ficam em
`target/doc/bdd/index.html`, `target/doc/bdd_infrastructure/index.html` e `target/doc/integration/index.html`.
Esses comandos documentam os testes sem executá-los e não precisam de Docker.

Para documentar somente a inicialização do executável, use:

```bash
cargo rustdoc --bin backend --all-features --locked -- --document-private-items -D warnings
```

O executável e a biblioteca têm o mesmo nome e usam o mesmo índice
`target/doc/backend/index.html`. O Cargo pode avisar sobre essa colisão;
execute novamente o comando da biblioteca para restaurar seu índice.

Valide os exemplos compiláveis da biblioteca com:

```bash
cargo test --doc --all-features --locked
```

O manifesto habilita avisos para itens públicos sem documentação, links Rustdoc
quebrados e HTML inválido. A CI existente usa Clippy com `-D warnings`, portanto
itens públicos sem Rustdoc impedem sua aprovação. A revisão dos itens privados e
da precisão dos contratos continua necessária; esses avisos não avaliam a
qualidade do texto. Os comandos de documentação acima também tratam avisos como
erros e devem ser executados ao alterar Rustdocs.

---

# Tecnologias

| Tecnologia | Uso |
|---|---|
| Rust | Backend |
| Axum | Framework HTTP |
| Tokio | Runtime assíncrono |
| SQLx | Banco de dados |
| PostgreSQL | Persistência |
| Firebase Authentication | Identidade |
| Microsoft Graph | Dados acadêmicos |
| Docker | Ambiente |

---

# Filosofia

O backend é uma API independente dos clientes.

O aplicativo Flutter é apenas um consumidor da API.

Futuramente, um frontend web poderá utilizar a mesma infraestrutura sem duplicar regras de negócio.

```
              Rust Backend

                    ↑

        ┌───────────┴───────────┐

        │                       │

Flutter Mobile             Web Frontend
```

As regras de negócio permanecem centralizadas no backend, enquanto diferentes clientes implementam apenas suas respectivas interfaces.

# Contrato HTTP (OpenAPI)

O contrato das rotas implementadas está em [`packages/api-contracts/openapi.yaml`](../packages/api-contracts/openapi.yaml), em OpenAPI 3.1. Ele descreve `GET /health`, `GET /ready` e `POST /auth/institutional/verify`, incluindo autenticação Firebase Bearer, token Microsoft no corpo, perfis de estudante e não estudante, validade e erros públicos. O backend serve esses caminhos sem prefixo `/v1`.

Ao alterar um handler, DTO ou mapeamento de erros, atualize o contrato no mesmo conjunto de alterações. O arquivo pode ser aberto em ferramentas compatíveis com OpenAPI 3.1; o backend ainda não serve uma interface Swagger ou um endpoint de download do contrato. A rota `/protected` dos testes não integra a API pública.
