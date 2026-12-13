# Roteiro de apresentação do CApp

**Duração sugerida — 25 a 30 minutos.** Comece com a eleição para que os
prazos corram enquanto você mostra as outras áreas. Volte a ela para votar
e apurar. Se houver pouco tempo, priorize a troca de CA, a diferença entre
estudante e gestão, uma interação completa e a eleição.

## Antes da apresentação

- Use o **CAEC**, de Engenharia de Computação, como contexto principal.
  Use o **CAEST**, de Estatística, para mostrar que escolher outro CA muda
  o mural, a agenda e as permissões da mesma conta.
- Entre como **Henrique** para demonstrar as ações de gestão do CAEC.
  Para mostrar a interface estudantil, deixe pronta uma segunda conta
  institucional com login funcional e sem cargo de gestão no CAEC. Uma
  conta institucional inédita permite demonstrar o primeiro acesso.
- Os perfis **Demo EC · Ana**, **Demo EC · Bruno**, **Demo EC · Carla**,
  **Demo EST · Beatriz**, **Demo EST · Diego** e **Demo EST · Luiza** são
  registros de demonstração no PostgreSQL. Confirme separadamente o acesso
  de qualquer conta que pretenda usar para entrar. Para a cerimônia eleitoral
  ao vivo, use contas que efetivamente conseguem autenticar no Firebase.
- Para demonstrar uma eleição com uma chapa, use **Henrique como comissão**
  e um **estudante de Engenharia de Computação como representante de chapa**.
  O servidor é a terceira autoridade. Para duas chapas, convide mais um
  estudante do curso. Após o encerramento, abra as contas da comissão e das
  chapas nas instalações do app que geraram as chaves.
- Confira se o app mostra o CAEC, uma notícia e a oficina de Git antes de
  começar. Desative a gravação da tela durante a digitação de credenciais.
- Deixe o [comprovante fictício](../output/pdf/comprovante-demonstracao-capp.pdf)
  fácil de localizar no aparelho e combine quem vai mostrar cada conta.
- Se o tempo for curto ou só houver uma conta acessível, ensaie a eleição
  completa com colegas antes da apresentação e leve a gravação do voto,
  recibo e apuração. Mostre ao vivo a configuração com a indicação pronta
  no banco. Uma eleição confidencial precisa das chaves das autoridades
  para publicar o manifesto e das contribuições delas para fechar a apuração.

### Subir e abrir no Android

O ambiente local usado neste roteiro publica o HTTPS na porta **3000**.
O certificado já contempla `localhost`, `127.0.0.1` e `10.0.2.2`. No `.env`
da raiz, aponte `ELECTION_SIGNING_KEY_FILE` para a chave da instalação,
por exemplo `.tls/eleicao-teste/election-signing.key`. Execute na raiz do CApp.

```bash
docker compose --profile backend up -d --build --wait

curl --fail --cacert .tls/eleicao-teste/backend.crt https://localhost:3000/ready
adb devices -l
```

No celular por USB, substitua `SERIAL_DO_ANDROID` pelo identificador exibido
pelo ADB. Copie o comprovante para usar nos formulários de upload.

```bash
capp_android=SERIAL_DO_ANDROID
adb -s "$capp_android" reverse tcp:3000 tcp:3000
adb -s "$capp_android" push output/pdf/comprovante-demonstracao-capp.pdf /sdcard/Download/
capp_cert="$(base64 -w0 .tls/eleicao-teste/backend.crt)"
cd mobile
flutter run -d "$capp_android" --dart-define-from-file=.env \
  --dart-define=BACKEND_BASE_URL=https://127.0.0.1:3000 \
  --dart-define="BACKEND_TLS_TRUST_PEM_BASE64=$capp_cert"
```

No emulador, use o identificador dele, normalmente `emulator-5554`, e
`https://10.0.2.2:3000`. O emulador acessa o host sem `adb reverse`. O fluxo
pelo CA selecionado encontra a eleição e recupera o manifesto pelo catálogo.

## 1. Identidade e contexto do app · 3 minutos

> “O CApp organiza o dia a dia dos centros acadêmicos. A conta confirma
> o vínculo institucional e o CA selecionado define o contexto das telas.”

1. Mostre a tela de entrada, as contas salvas e as opções **Entrar com
   e-mail e senha** e **Entrar com Microsoft**. No primeiro acesso de uma
   conta inédita, entre pela Microsoft, mostre os dados institucionais
   retornados e complete apelido, período atual e semestre de ingresso.
   O vínculo de estudante e o curso vêm da verificação institucional.
2. Mostre a etapa de e-mail e senha como opção de login complementar.
   Se estiver usando uma conta já cadastrada, abra **Conta → Editar perfil**
   para demonstrar a atualização dos dados e o CA favorito.
3. Toque no seletor de CA no cabeçalho e busque **CAEC** e **CAEST**. Mostre
   o **Início** e o rodapé com os ícones de Início, Notícias, CA, Eventos e
   Conta. Troque para o CAEST, abra a agenda e volte ao CAEC. A conta continua
   sendo a mesma. O CA ativo acompanha a navegação.
4. Na aba **Conta**, toque no apelido para mostrar o seletor de contas e
   **Adicionar conta**. Deixe a demonstração de logout para o encerramento.

## 2. Eleições · configuração e inscrição · 4 minutos

> “A gestão indica a comissão. A comissão cria a eleição e os estudantes
> inscrevem suas próprias chapas.”

1. Como gestor do CAEC, abra **CA → Eleições**. Use **Definir duração do
   mandato** para salvar o número de meses. Em **Indicar comissão eleitoral**,
   demonstre a busca pelo apelido. Use a indicação de **Henrique** ou faça
   outra durante a aula.
2. Na conta indicada, toque em **Configurar eleição**. Selecione **Voto
   confidencial** e informe o início, o encerramento e a data de posse.
   Para o ensaio ao vivo, planeje início em 14 minutos e fim em 20 minutos.
3. Como estudante do curso representado, abra **CA → Eleições → Eleição em
   preparação → Chapas e inscrições → Inscrever chapa**. Inscreva **Aurora**
   com a própria conta e preencha os cargos obrigatórios. Para uma segunda
   chapa, inscreva **Horizonte** usando outra conta.
4. Enquanto as inscrições estiverem abertas, passe aos blocos de CA,
   comunicação e participação. No horário marcado, o backend fecha as
   inscrições e abre a votação com o manifesto das chapas inscritas.

## 3. CA, gestão e mandatos · 3 minutos

1. Abra a aba **CA**. Mostre nome, sigla, cursos representados e integrantes.
   Em **Gestão**, abra **Histórico de gestões** e mostre
   **Gestão anterior · Conexão** ao lado da gestão vigente.
2. Entre em **Gestão e integrantes → Cargos da gestão**. Mostre os cargos
   existentes. Para demonstrar um cargo personalizado, crie **Comunicação da
   semana de acolhimento**, com limite de duas pessoas e a permissão que
   deseja apresentar. Vincule um integrante e mostre como alterar o limite
   ou desvinculá-lo. Arquive o cargo depois de remover os vínculos ativos.
3. Pelo seletor do cabeçalho, abra **Criar CA**. Mostre a seleção de cursos,
   nome, sigla opcional, datas do primeiro mandato e composição. O cargo
   obrigatório é o de presidente e o autor do cadastro pode indicar outra
   conta. Use o nome **Centro Acadêmico de Demonstração** e a sigla **CAD**
   se quiser concluir. Se for demonstrar encerramento e sucessão, faça no
   CA de ensaio para manter o CAEC pronto para os blocos seguintes.

## 4. Notícias e eventos · 4 minutos

### Notícias

1. Em **Notícias**, abra **Demo · Semana de acolhimento**. Mostre
   **Criar notícia** e o formulário de proposta. Como estudante, use o
   título **Grupo de estudos para ingressantes** e envie para homologação.
2. Como gestor do CAEC, abra **Ver pendentes de homologação** e revise
   **Demo · Inscrições para o grupo de estudos**. Aprove e volte para
   **Ver publicadas** para mostrar que ela chegou ao mural.
3. Use **Compartilhamentos recebidos** no CAEC e aceite
   **Demo · Oficina de dados para todos os cursos**, enviada pelo CAEST.
   Depois troque para o CAEST e encontre **Demo · Calendário de monitorias**,
   notícia do CAEC já aceita no mural de destino. Se fizer uma nova
   proposta, use **Compartilhar com outro CA** numa notícia publicada e
   conclua a aprovação com uma conta gestora do CA destinatário.

### Eventos

1. Abra **Eventos** e entre em **Demo · Oficina de Git**. Faça uma inscrição,
   volte à agenda, abra o evento novamente e cancele a inscrição. O
   **Demo · Visita ao laboratório** tem uma vaga já preenchida para testar
   a entrada na lista de espera.
2. Com a conta de gestão, abra **Rascunhos e pendentes** e revise
   **Demo · Roda de conversa no CA**. Mostre que a opção de local
   **Ambiente físico do CA** exige homologação. Aprove e volte à agenda
   publicada. Se sobrar tempo, mostre a edição ou criação de outro evento
   pela interface e os campos de datas, local e vagas.

## 5. Demandas, consultas e participação · 4 minutos

1. Em **CA → Demandas**, alterne entre os fóruns institucional e de espaço
   físico. Abra **Demo · Ajustar horário de monitoria**, leia o histórico,
   faça um comentário e, como gestor, responda e atualize o status. Abra
   **Demo · Revisar as tomadas da sala do CA** para mostrar a demanda do
   espaço físico. **Nova demanda** abre o formulário de criação.
2. No sino **Notificações de demandas**, abra **Resposta do CAEST**. A
   notificação aponta para a demanda **Demo · Acesso às oficinas de
   Estatística**, do CAEST. Isso mostra que uma notificação carrega o
   contexto da demanda mesmo se a navegação principal estiver no CAEC.
3. Em **CA → Consultas**, abra **Demo · Qual oficina deve abrir a semana?**.
   Vote em **Oficina de Git**, abra a discussão e escreva uma mensagem.
   Como gestor, encerre a votação, confira os totais e reabra a discussão.
   Mostre também **Demo · Melhor turno para monitoria**, com voto
   identificado, e **Demo · Recomendações para a sala de estudos**, que
   tem apenas discussão.
4. Em **+ Nova consulta**, mostre a configuração separada de acesso,
   discussão, elegibilidade de voto e acesso aos resultados. Se criar uma
   enquete, informe duas alternativas, uma por linha. O voto secreto da
   consulta exibe uma contagem agregada. A eleição usa o protocolo próprio
   de autoridades, cédula cifrada e auditoria.

## 6. Materiais, FAQ, prestação de contas e apadrinhamento · 5 minutos

| Área | O que mostrar |
| --- | --- |
| **Materiais** | Em **CA → Materiais**, filtre por **Introdução à Computação** e abra **Demo · Pro Git em português**. Como gestor, toque em **Publicar material**, selecione a disciplina e mostre as opções de link ou PDF. O CAEST tem seu próprio material de Estatística Aplicada. |
| **FAQ** | Em **CA → FAQ**, busque **monitoria**. Mostre a pergunta encontrada e **Nova pergunta** ou **Editar** na conta gestora. Busque **oficinas** no CAEST para comparar o conteúdo. |
| **Prestação de contas** | Abra **CA → Prestação de contas**. Mostre **R$ 240,00** de receita e **R$ 85,50** de despesa. Toque em **Salvar comprovante**. Em **Publicar lançamento**, mostre Receita/Despesa, descrição, valor e **Selecionar comprovante PDF**. Use o arquivo fictício copiado para a pasta de downloads. |
| **Apadrinhamento** | No **Início**, abra **Demo · Acolhimento de ingressantes** e mostre o formulário de inscrição como calouro ou veterano. Em **CA → Apadrinhamento**, mostre **Histórico**, **Iniciar apadrinhamento** e **Gerenciar apadrinhamento**. Abra o programa ativo e mostre a lista de participantes. No pareamento manual, selecione **Demo EC · Carla** como caloura, use **Sugerir padrinho do mesmo curso** para localizar **Demo EC · Bruno** e confirme o par. |

## 7. Eleições · voto, recibo, apuração e auditoria · 4 minutos

1. Durante a votação, volte a **Início** ou **CA → Eleições**. Abra a
   eleição publicada. Mostre a chapa inscrita e a opção **Voto nulo**.
2. Vote em **Aurora** com uma conta elegível e confira **Recibo validado**.
   Com outra conta, vote em **Horizonte** ou em **Nulo**. Cada conta pode
   registrar um único voto.
3. Após o prazo, abra o **Quadro de votos**. Mostre as cédulas cifradas e a
   apuração enquanto aguarda as autoridades. Abra o app em cada instalação
   custodiante com a conta da comissão ou da chapa correspondente. O app
   tenta entregar as contribuições ao backend.
4. Confira os totais no **Quadro de votos**. Em **Auditar apuração**, use
   **Baixar e verificar** e demonstre **Verificar cópia local**. Para avaliar
   a completude, compare com um recibo ou checkpoint guardado à parte.
5. Se a data de posse já chegou, abra **CA → Gestão** para mostrar a chapa
   empossada. Se o resultado foi empate ou todos votaram nulo, mostre o
   resultado publicado e a nova eleição aberta no catálogo.

> “A autenticação identifica quem pode votar. O voto é cifrado no
> dispositivo. O recibo permite conferir a inclusão, e a apuração combina
> as contribuições das autoridades sobre o total cifrado.”

Para repetir a cerimônia ou ajustar o cronograma, consulte o
[roteiro eleitoral detalhado](../deploy/elections/README.md).

## 8. Encerramento · 1 minuto

Na aba **Conta**, mostre **Sair da conta**. **Exigir login** vem marcado e
mantém a conta no seletor. Mostre a diferença marcando **Esquecer conta**
em uma conta de ensaio. A entrada só volta depois da limpeza. Termine
mostrando novamente o seletor e a possibilidade de adicionar outra conta.

## Como reaplicar os dados de demonstração

O seed depende da instituição, dos CAs e dos perfis de ensaio que já
existem neste banco. Ele acrescenta registros com IDs estáveis e preserva
edições, votos e revisões feitos durante a demonstração. As datas de
eventos, consultas e programas são relativas à primeira aplicação.

```bash
capp_demo_pdf="$(base64 -w0 output/pdf/comprovante-demonstracao-capp.pdf)"
docker compose exec -T postgres sh -c \
  'exec psql -X -v ON_ERROR_STOP=1 -U "$POSTGRES_USER" -d "$POSTGRES_DB" "$@"' sh \
  -v "demo_pdf=$capp_demo_pdf" < backend/seeds/apresentacao.sql
```

O seed fornece o estado inicial dos exemplos. Faça as ações ao vivo para
mostrar os efeitos da interface. Uma apresentação repetida pode usar uma
nova proposta, consulta ou eleição em vez de refazer uma ação já concluída.
