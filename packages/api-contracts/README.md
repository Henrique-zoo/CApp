# Contratos da API CApp

Para verificar uma exportação eleitoral contra recibos guardados fora do
servidor, consulte o [auditor independente do quadro](elections/AUDITOR.md).

## Fonte de verdade

O arquivo `openapi.yaml` é a especificação OpenAPI dos endpoints implementados
pelo backend. Alterações em rotas, métodos HTTP, autenticação, DTOs, respostas
ou códigos de erro públicos devem atualizar esse arquivo na mesma alteração
que modifica a implementação.

A especificação atual usa OpenAPI 3.1.0. Os caminhos são servidos sem prefixo
de versão `/v1`. A propriedade `info.version` representa a versão do contrato,
não uma versão de URL nem a versão do pacote Rust do backend.

## Contrato eleitoral em definição

`elections/` contém o protocolo v1 da issue #377: perfil de parâmetros,
schemas dos objetos compartilhados, interfaces entre implementações,
matriz de segurança e vetores públicos. O fluxo admite chapa única e usa as
contas Firebase do CApp. O OpenAPI referencia os schemas deste diretório.

O OpenAPI 5.0.0 usa `SignedBallotSubmission` para enviar o voto. A API inclui
a eleição da rota e a conta autenticada ao reconstruir o objeto `Ballot`
coberto pela assinatura. O quadro continua publicando o envelope completo.
App e backend devem ser atualizados juntos nesta mudança de desenvolvimento.

A especificação do fluxo, responsabilidades, codificação e limites está no
[Rustdoc do módulo eleitoral](../../backend/src/modules/elections/mod.rs).
Os vetores usam parâmetros de grupo reais e material sintético de teste;
nenhuma chave privada é versionada. O validador de fixtures não substitui
o servidor de votação ou o auditor independente do produto.

O app se conecta diretamente ao backend Rust por HTTPS e valida o certificado
do servidor. O [roteiro HTTPS](../../deploy/https/README.md) descreve a
configuração e os testes do transporte.

Instale `requirements-ci.txt` em um ambiente virtual e mantenha OpenSSL no
PATH. Da raiz do repositório, execute:

```bash
python -m unittest discover \
  -s packages/api-contracts/scripts \
  -p 'test_election_contracts.py' -v

python packages/api-contracts/scripts/validate_election_contracts.py
```

A CI executa os mesmos testes. Consumidores Rust/Dart devem usar os vetores
versionados para conferir seus próprios bytes e verificações. Alterar o
protocolo exige revisar perfil, schemas, vetores e consumidores afetados;
não regenerar expectativas automaticamente durante a validação.

## Contrato eleitoral

O [perfil criptográfico](elections/profile.json) fixa os prefixos por `kind`.
Cada prefixo termina com um byte NUL. A assinatura, o hash de uma evidência e
o desafio de uma prova usam o prefixo correspondente seguido do payload em
UTF-8 JCS (RFC 8785). Os [schemas eleitorais](elections/schemas.json) são
referenciados pelo OpenAPI, e o Rust, o Flutter e o auditor Python conferem os
mesmos [vetores](elections/vectors.json).

A [submissão HTTP](examples/election-ballot-submission.json) contém o hash do manifesto,
a chave pública, as cifras e a assinatura. O backend recupera `electionId`
da rota e `accountId` da conta autenticada e reconstitui a cédula pública sem
`version` nem `kind`, usando o domínio criptográfico específico da cédula. O registro público contém
essa cédula completa, e a resposta distingue primeiro aceite e reenvio.

## Contrato de materiais

A versão 5.2.0 inclui seleção de CAs, catálogo de disciplinas, publicação de
links e PDFs, consulta e download protegido. O backend associa a publicação à
conta autenticada e ao CA da rota. `Idempotency-Key` é um UUID da tentativa de
publicação. O Flutter usa o transporte de materiais em
`mobile/lib/src/infrastructure/backend/materials/materials_api.dart`.
As rotas são exercitadas em `backend/tests/integration/http/materials.rs`.

A versão 5.3.0 acrescenta a alteração de disciplina no CA do material.
A operação exige permissão de gerenciamento nesse CA. O reenvio da
publicação original com a mesma chave preserva a disciplina atual.

## Contrato de apadrinhamento

A versão 5.4.0 acrescenta a configuração HTTP do programa de apadrinhamento
(§ 9.4 e § 9.6): criação em rascunho, leitura e substituição da configuração,
abertura e encerramento. A versão 5.5.0 acrescenta a inscrição e o
gerenciamento de participantes (§ 9.1): listagem de programas abertos,
inscrição, consulta e saída da própria conta, listagem e remoção pelo gestor.
A versão 5.6.0 acrescenta o pareamento manual (§ 9.2): confirmação do par de
padrinho e afilhado e listagem dos vínculos do programa pelo gestor.
O Flutter usa
`mobile/lib/src/infrastructure/backend/mentorship/mentorship_api.dart`.
As rotas são exercitadas em `backend/tests/integration/http/mentorship.rs`.

## Versionamento

A versão do contrato segue Semantic Versioning (`MAJOR.MINOR.PATCH`).

| Tipo | Quando utilizar | Exemplos |
| --- | --- | --- |
| PATCH | Correções que não alteram o comportamento observável do protocolo. | Correção de descrições, exemplos e documentação. |
| MINOR | Adições compatíveis com todos os clientes ainda suportados. | Nova operação ou propriedade opcional cujo recebimento seja seguro para clientes existentes. |
| MAJOR | Mudanças incompatíveis com pelo menos um cliente suportado. | Remover ou renomear rota ou campo, exigir propriedade antes opcional, mudar tipo ou nulabilidade, restringir entrada aceita ou alterar autenticação e semântica de respostas existentes. |

Uma alteração aditiva só é considerada compatível depois de verificar como
os clientes suportados lidam com o novo conteúdo. Novos valores de enumeração
ou novas variantes de uma resposta discriminada, por exemplo, podem quebrar
clientes que não possuem tratamento genérico.

Códigos de erro novos podem ser adicionados em uma versão MINOR quando o
envelope e os status existentes forem preservados e os clientes suportados
tratarem códigos desconhecidos com segurança. Alterar o significado de um
código existente é uma mudança MAJOR.

A versão do contrato deve ser atualizada em `info.version` no mesmo PR da
mudança de protocolo. O [OASDiff 1.38.0](https://github.com/oasdiff/oasdiff/releases/tag/v1.38.0)
usa `MISSING-VERSION-BUMP` para bloquear
alterações incompatíveis sem aumento MAJOR, inclusive versões iguais, menores
ou inválidas. As incompatibilidades continuam visíveis no relatório quando o
aumento MAJOR permite a mudança. Uma alteração compatível não exige aumento
MAJOR; a escolha entre MINOR e PATCH deve seguir a tabela acima.

Aumentar a versão MAJOR não torna uma remoção automaticamente compatível com
clientes antigos. Se versões diferentes do aplicativo precisarem coexistir,
o backend deverá preservar as operações antigas durante a migração, por
exemplo, oferecendo uma nova operação ou rota e descontinuando a anterior
gradualmente.

## Relação entre contratos e versões do aplicativo

Cada versão publicada do aplicativo deve ser registrada junto da versão do
contrato contra a qual foi desenvolvida e testada.

| Versão do contrato | Versão Flutter (`pubspec.yaml`) | Situação |
| --- | --- | --- |
| 4.0.0 | 1.0.0+1 | Curso institucional validado e sugestão transitória de e-mail. |
| 4.2.0 | 1.0.0+1 | Cadastro facultativo da chave eleitoral e consulta da própria participação. |
| 4.3.0 | 1.0.0+1 | Envio da cédula assinada e recuperação do recibo no Android. |

A tabela deve ser atualizada ao preparar uma nova versão do aplicativo ou
do contrato. Versões não registradas não recebem garantia de compatibilidade
por esta política.

A versão de build do Flutter (`+N`) faz parte da identificação do aplicativo,
mas não altera a versão SemVer do contrato.

## Rastreabilidade dos endpoints implementados

A especificação `openapi.yaml` documenta os endpoints HTTP atualmente
registrados pelo backend. A tabela relaciona cada contrato à implementação,
ao cliente Flutter e aos testes identificados, facilitando a análise de
compatibilidade durante a evolução da API.

| Endpoint | Implementação no backend | Cliente Flutter | Testes identificados |
| --- | --- | --- | --- |
| `GET /health` | `backend/src/api/router.rs` | `mobile/lib/src/infrastructure/backend/monitoring/monitoring_api.dart` | `mobile/test/src/infrastructure/backend/monitoring/monitoring_api_test.dart` |
| `GET /ready` | `backend/src/api/router.rs` | `mobile/lib/src/infrastructure/backend/monitoring/monitoring_api.dart` | `mobile/test/src/infrastructure/backend/monitoring/monitoring_api_test.dart` |
| `GET /elections/{id}/registration/me`, `PUT /elections/{id}/registration/me` | `backend/src/modules/elections/api/handlers.rs` | `mobile/lib/src/infrastructure/backend/elections/registration_api.dart` | `backend/tests/integration/repositories/election_board/registration.rs` e `mobile/test/src/modules/elections/voter_registration_client_test.dart` |
| `POST /elections/{id}/ballots` | `backend/src/modules/elections/api/handlers.rs` | `mobile/lib/src/infrastructure/backend/elections/ballot_api.dart` | `backend/tests/integration/repositories/election_board/ballots.rs` |
| `POST /auth/institutional/verify` | `backend/src/modules/identity/api/` | `mobile/lib/src/infrastructure/backend/identity/identity_api.dart` | `backend/src/modules/identity/api/tests.rs`, `backend/tests/integration/http/identity.rs`, `mobile/test/src/infrastructure/backend/identity/identity_api_test.dart` e `mobile/test/src/modules/identity/infrastructure/backend/backend_institutional_identity_gateway_test.dart` |
| `GET /auth/session` | `backend/src/modules/identity/api/` | `mobile/lib/src/infrastructure/backend/identity/identity_api.dart` | `backend/tests/integration/http/identity.rs`, `mobile/test/src/infrastructure/backend/identity/identity_api_test.dart` e `mobile/test/src/modules/identity/application/account_session_test.dart` |
| `PUT /users/me/profile` | `backend/src/modules/identity/api/` | `mobile/lib/src/infrastructure/backend/identity/identity_api.dart` | `backend/tests/integration/http/identity.rs`, `mobile/test/src/infrastructure/backend/identity/identity_api_test.dart` e `mobile/test/src/modules/identity/application/account_session_test.dart` |

### Cobertura e validação de compatibilidade

- **Saúde (`GET /health`):** o teste Flutter verifica a mensagem textual
  definida no contrato e o caminho da requisição.
- **Prontidão (`GET /ready`):** os testes Flutter verificam a requisição
  pública e o tratamento de respostas HTTP que não confirmam prontidão.
- **Identidade institucional (`POST /auth/institutional/verify`):**
  os testes do backend exercitam a API de identidade; os testes Flutter
  verificam requisições, respostas, erros e a conversão dos campos
  recebidos, incluindo campos opcionais nulos.
- **Conta interna:** os testes de restauração e conclusão do perfil verificam
  a reutilização da evidência vigente, a conta incompleta e a ativação após
  validar o perfil e a credencial interna.
- **Exemplos OpenAPI:** o script
  `packages/api-contracts/scripts/validate_examples.py` valida exemplos
  externos (`externalValue`) e inline (`example` e `examples.*.value`)
  contra os schemas correspondentes do OpenAPI 3.1.
- **Alterações incompatíveis:** o workflow
  `.github/workflows/api-contracts.yml` utiliza OASDiff para comparar
  a especificação da pull request com o commit-base exato.

Os testes HTTP específicos de `/health` e `/ready` no backend não foram
identificados nesta revisão. Os testes Flutter e a validação dos exemplos
não substituem testes de integração HTTP do backend.

Esta matriz representa os endpoints atualmente implementados; novos
endpoints devem ser acrescentados quando forem registrados e documentados
no OpenAPI.

## Exemplos compartilhados e semântica dos campos

Os exemplos JSON em `examples/` são a referência compartilhada entre a
documentação OpenAPI e os testes automatizados do backend e do aplicativo.
O `openapi.yaml` os referencia por `externalValue`; os testes Rust leem os
mesmos arquivos em tempo de compilação, e os testes Flutter os carregam
durante a execução.

Os exemplos atuais cobrem:

| Arquivo | Comportamento representado |
| --- | --- |
| `institutional-auth-request.json` | Corpo da requisição de verificação institucional. |
| `institutional-verification-student.json` | Estudante com nome e curso informados e sugestão transitória de e-mail. |
| `institutional-verification-student-null-fields.json` | Estudante com curso informado, nome nulo e sem sugestão de e-mail. |
| `institutional-verification-non-student.json` | Pessoa sem confirmação estudantil; mesmo formato usado quando falta curso. |
| `api-error-unknown-institution.json` | Erro público para instituição não cadastrada. |

As três respostas de verificação contêm o envelope atual: `user` com a conta
incompleta e `verification` com perfil Microsoft, resumo da instituição e prazo.
Os testes Rust comparam a serialização da evidência com `verification` dos
exemplos; os testes Flutter desserializam a resposta completa e verificam os
valores convertidos, incluindo os UUIDs e a sigla opcional da instituição.

Os valores desses arquivos são fictícios e destinados exclusivamente à
documentação e aos testes. Não devem conter tokens reais, credenciais ou
dados pessoais.

### Campos obrigatórios, nulos e ausentes

A presença de uma propriedade e a possibilidade de seu valor ser `null`
são regras distintas do contrato:

- `microsoftAccessToken` é obrigatório e deve ser uma string não vazia.
  O backend não aplica `trim` antes de consultar o provedor.
- `user` e `verification` são obrigatórios na resposta da verificação.
  Na restauração, `verification` pode ser nulo quando é necessário sincronizar.
- `verification.profile.name` deve estar presente e aceita string ou `null`.
- `suggestedEmail` é opcional e exclusivo da resposta de verificação para contas
  `incomplete`, quando o Graph informa um endereço. Não integra o perfil institucional,
  a resposta de restauração ou os caches. Contas ativas preservam o e-mail escolhido
  para a credencial Firebase e não recebem novamente a sugestão.
- O perfil interno não recebe `institutionalEmail`; o único e-mail persistido é o
  endereço escolhido e confirmado pelo Firebase.
- Quando `affiliation.type` é `student`, `courseName` deve estar presente,
  com uma string não vazia fornecida pelo Graph.
- Quando `affiliation.type` é `nonStudent`, `courseName` não é retornado.
  Essa variante também é usada quando o grupo estudantil é confirmado, mas o
  Graph não informa um curso não vazio. O usuário entra com acesso limitado,
  sem direitos de estudante em nenhum CA e com aviso explícito no aplicativo.
  O perfil interno e seu formulário não aceitam um curso declarado.
- `verification.institution.acronym` deve estar presente, podendo ser nulo.
- `verification.expiresAt` é obrigatório e representa a expiração da evidência
  institucional em data e hora RFC 3339. A validade é de 120 dias e sua
  reutilização não estende o prazo.

Portanto, substituir um campo nulo por um campo omitido não é necessariamente
uma alteração compatível. A propriedade `required` e a nulabilidade precisam
ser avaliadas separadamente ao modificar os schemas.

### Envelope e códigos de erro

As respostas de erro da operação institucional utilizam o envelope
`{"error":{"code":"...","message":"...","details":null}}`.

- `error.code` é o identificador estável para tratamento programático.
  Clientes não devem depender do texto de `message` para classificar erros.
- `error.message` é uma mensagem pública legível e não deve expor diagnósticos
  internos, credenciais ou informações sensíveis.
- `error.details` deve estar presente no envelope. Nos erros atualmente
  documentados para a verificação institucional, seu valor é `null`.

Códigos conhecidos devem receber o tratamento correspondente à sua semântica.
Quando um cliente receber um código ainda desconhecido, deve evitar falhar
na desserialização do envelope e aplicar um tratamento seguro baseado no
status HTTP ou em uma falha genérica apropriada. A inclusão de um novo código
deve ser acompanhada de testes e atualização da documentação.

## Compatibilidade e suporte

Enquanto uma versão do aplicativo estiver registrada como suportada, o
backend deve preservar o protocolo que essa versão utiliza.

O encerramento do suporte de uma versão publicada do aplicativo deve ser
anunciado com antecedência mínima de 180 dias corridos. A data de fim do
suporte deve ser registrada na matriz de versões quando for definida.

Recursos estáveis da API que precisem ser removidos devem passar por
descontinuação:

1. Marcar a operação ou propriedade como `deprecated: true`.
2. Informar uma data `x-sunset` no formato `YYYY-MM-DD`, respeitando pelo
   menos 180 dias corridos de antecedência.
3. Manter o comportamento anterior até a data de encerramento anunciada.
4. Remover o recurso somente na data anunciada ou depois dela, verificando
   que nenhum cliente ainda suportado depende dele.

O CI aplica o prazo de 180 dias às descontinuações estáveis suportadas pelo
OASDiff. Recursos não cobertos pela verificação automatizada continuam
sujeitos à revisão de compatibilidade.

Se uma versão suportada do aplicativo ainda utilizar um recurso, seu suporte
deve ser estendido ou o aplicativo deve ser migrado antes da remoção.

## Processo de alteração

Todo PR que alterar o contrato deve:

1. Atualizar `openapi.yaml` junto da implementação ou do cliente afetado.
2. Atualizar `info.version` de acordo com a política SemVer.
3. Atualizar os arquivos em `examples/` quando os exemplos ou formatos
   compartilhados forem afetados, mantendo-os coerentes com os schemas.
4. Considerar todas as versões do aplicativo registradas como suportadas.
5. Incluir ou atualizar testes do backend e do aplicativo quando o protocolo
   ou os DTOs forem modificados. Os testes devem consumir os exemplos
   compartilhados, em vez de manter cópias independentes dos mesmos JSONs.
6. Descrever no PR o impacto sobre os consumidores e a estratégia de migração,
   quando aplicável.

O workflow executa as seguintes verificações:

1. Instala as dependências Python declaradas em `requirements-ci.txt`.
2. Executa `scripts/validate_examples.py`, que percorre as operações HTTP
   e valida cada arquivo JSON referenciado por `externalValue` contra o
   schema correspondente de requisição ou resposta. A validação utiliza
   JSON Schema Draft 2020-12, compatível com OpenAPI 3.1, e verifica também
   se as referências são arquivos locais existentes dentro deste pacote.
3. Valida a especificação OpenAPI com Redocly.
4. Em pull requests, verifica se alterações na implementação HTTP do
   backend estão acompanhadas de uma atualização do contrato.
5. Compara a especificação proposta com a versão exata do commit-base da
   pull request usando OASDiff, para identificar alterações incompatíveis.

As configurações do OASDiff ficam neste pacote: `.oasdiff.yaml` define a política
e `.oasdiff-err-ignore.txt` registra exceções aprovadas. O workflow seleciona a configuração por
`OASDIFF_CONFIG=packages/api-contracts/.oasdiff.yaml`. Os caminhos dos arquivos
auxiliares são relativos ao diretório da própria configuração.

CI e validação local usam **OASDiff 1.38.0**. O workflow fixa a revisão da ação
que contém essa versão, e `test_oasdiff_policy.py` executa a imagem oficial
`tufin/oasdiff:v1.38.0` com a configuração real do pacote. Os testes verificam
mudanças incompatíveis com versão igual, menor, inválida ou com aumento apenas
MINOR, além da aceitação de aumento MAJOR e de contratos sem quebra.

As regras `api-version-not-bumped`, `api-version-decreased` e
`api-major-version-not-bumped` foram removidas no OASDiff 1.38.0; a política
nativa substitui o antigo arquivo de níveis de severidade. Para executar os
testes dessa política, com Docker disponível:

```bash
python -m unittest discover \
  -s packages/api-contracts/scripts \
  -p 'test_oasdiff_policy.py' -v
```

Para executar localmente a validação dos exemplos, instale as dependências
em um ambiente virtual Python e execute:

```bash
python3 -m venv .venv
source .venv/bin/activate
python -m pip install -r packages/api-contracts/requirements-ci.txt
python packages/api-contracts/scripts/validate_examples.py
deactivate
```

A comparação de compatibilidade utiliza o SHA-base registrado no evento da
pull request, evitando que atualizações posteriores da branch de destino
alterem a referência usada durante a execução do workflow. Alterações em
qualquer arquivo de `packages/api-contracts/` também acionam os workflows
de testes do backend e do aplicativo.

A comparação de especificações identifica mudanças incompatíveis declaradas
no OpenAPI; ela não substitui testes da implementação real. Os testes do
backend e do aplicativo continuam necessários para verificar os exemplos
e os comportamentos HTTP implementados.

## Exceções

Uma alteração incompatível intencional exige:

- justificativa e referência à issue ou decisão que aprovou a mudança;
- identificação das versões suportadas afetadas;
- estratégia de migração e data de encerramento da compatibilidade anterior;
- atualização da versão MAJOR do contrato;
- aprovação explícita dos mantenedores responsáveis.

O CI verifica o aumento de versão. A justificativa, o plano de migração e a
aprovação continuam fazendo parte da revisão da PR; uma execução bem-sucedida
da ferramenta não declara clientes antigos compatíveis com o novo contrato.

A alternativa preferencial é introduzir o novo comportamento sem remover
imediatamente o anterior e aplicar o processo de descontinuação.

Quando uma exceção exigir ignorar uma detecção específica do OASDiff, a
exceção deve ser restrita à operação e à mudança aprovadas, registrada em
arquivo de exceções versionado e acompanhada da justificativa e referência
à aprovação. Não se deve desabilitar globalmente a detecção de mudanças
incompatíveis.

Exceções emergenciais, como correções necessárias por segurança, também
devem registrar o impacto sobre os clientes e a decisão dos mantenedores.

### Registro técnico de exceções

As exceções a findings de nível ERR aprovadas pelos mantenedores devem ser
registradas em `.oasdiff-err-ignore.txt`.

Cada linha identifica especificamente o endpoint e a descrição da alteração
que pode ser ignorada. O formato segue as regras de correspondência do OASDiff.

Não são permitidos padrões genéricos que ignorem uma rota inteira ou uma
categoria ampla de mudanças. A justificativa, a issue ou decisão de aprovação,
as versões afetadas e a estratégia de migração devem constar no PR.

O arquivo vazio significa que não há exceções ativas. Uma exceção deve ser
removida assim que deixar de ser necessária.

## Exceções da validação Redocly

O arquivo `.redocly.lint-ignore.yaml`, neste pacote, registra exceções pontuais
para regras
que não podem ser atendidas corretamente com as informações e os
comportamentos atualmente definidos pelo projeto:

- **`no-empty-servers`**: ainda não existe uma URL canônica de implantação
  definida para a API. A especificação não utiliza endereços fictícios ou
  referências a `localhost`.
- **`info-license`**: a licença do projeto ainda não foi formalmente definida.
- **`operation-4xx-response` em `/health` e `/ready`**: esses endpoints não
  recebem dados de entrada que justifiquem respostas 4XX. `/health` informa
  a saúde do processo, enquanto `/ready` informa a disponibilidade do
  PostgreSQL por meio de respostas 200 ou 503.

As exceções são limitadas aos respectivos nós da especificação. As regras
Redocly continuam sendo aplicadas às demais operações. Quando o projeto
definir uma licença ou uma URL oficial de implantação, as exceções
correspondentes deverão ser removidas.

`redocly.yaml` mantém o conjunto de regras `recommended`, usado pelo lint. O
workflow fornece `--config packages/api-contracts/redocly.yaml` para carregar
essa configuração e as exceções no mesmo diretório. Para executar da raiz:

```bash
npx @redocly/cli@2.73.0 lint packages/api-contracts/openapi.yaml \
  --config packages/api-contracts/redocly.yaml
```
