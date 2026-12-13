# Demonstração da eleição segura no CApp

O roteiro usa duas chapas, três eleitores e quatro autoridades criptográficas.
O backend representa uma autoridade. A comissão e cada chapa têm um
representante designado para esta eleição. As designações usam contas CApp
reais de teste antes da cerimônia.

As assinaturas e referências do manifesto usam os domínios do
[perfil eleitoral](../../packages/api-contracts/elections/profile.json).
Se a demonstração anterior usou o prefixo genérico, crie outra eleição e
use uma nova eleição para que os dispositivos gerem credenciais com o perfil atual.

## Ambiente

Use um banco novo para testar esta branch. O esquema eleitoral foi consolidado
e o SQLx rejeita bancos que já tenham aplicado as versões eleitorais anteriores.

1. Configure Firebase Auth e App Check no projeto de teste e gere a configuração
   Android com FlutterFire. Provisionar as contas no app é parte da preparação.
2. Prepare três contas CApp com login próprio. Configure o CA de teste,
   sua instituição e os cursos em `academic_center_course`. Cada eleitor
   precisa de vínculo institucional vigente em um desses cursos. Guarde os
   e-mails e as senhas do ensaio em um roteiro local.
3. Suba o backend com o [guia HTTPS](../https/README.md), o PostgreSQL e a
   chave RSA privada do servidor em `ELECTION_SIGNING_KEY_FILE`. O cadastro, a
   eleição e as requisições do app usam a mesma instalação. Mantenha a hora dos
   dispositivos e do servidor sincronizadas.

   Execute da raiz, depois de configurar o ambiente e gerar o certificado TLS
   e a chave de assinatura eleitoral pelo guia HTTPS. Use a mesma chave de
   assinatura nas próximas execuções da instalação.

   ```bash
   docker compose --profile backend up -d --build --wait
   ```

4. Em **CA → Eleições**, use **Definir duração do mandato** e **Indicar comissão
   eleitoral** com a conta de gestão. Na conta indicada, abra **Configurar
   eleição**, escolha a modalidade e informe início, fim e data de posse. Nas
   contas de estudantes, abra **Chapas e inscrições**, inscreva **Aurora** e
   **Horizonte** e preencha os cargos obrigatórios. As inscrições vão até a
   abertura da votação. No modo confidencial, cada instalação guarda a chave
   da autoridade durante a configuração ou inscrição.

   Para ensaiar o protocolo de chaves com uma eleição legada via SQL, use os UUIDs
   das contas e do CA provisionado.
   Informe horários com segundos inteiros e fuso explícito.

   ```bash
   docker compose exec -T postgres sh -c \
     'exec psql -U "$POSTGRES_USER" -d "$POSTGRES_DB" "$@"' sh \
     -v election_id="$ELECTION_ID" \
     -v center_id="$CENTER_ID" \
     -v commission_id="$COMMISSION_ACCOUNT_ID" \
     -v slate_a_account_id="$AURORA_ACCOUNT_ID" \
     -v slate_b_account_id="$HORIZONTE_ACCOUNT_ID" \
     -v starts_at="$STARTS_AT" -v ends_at="$ENDS_AT" \
     < backend/seeds/election_demo.sql
   ```

5. Para um Android físico via USB, autorize a depuração no aparelho. O arquivo
   local `mobile/.env` fornece
   a configuração MSAL e o token de depuração do App Check. Ajuste o caminho
   de leitura do certificado público se o gerou em outro local.

   ```bash
   adb devices -l
   adb reverse tcp:8443 tcp:8443
   public_cert="$(base64 < .tls/backend.crt | tr -d '\r\n')"
   cd mobile
   flutter run --debug -d "$(adb get-serialno)" \
     --dart-define-from-file=.env \
     --dart-define=BACKEND_BASE_URL=https://127.0.0.1:8443 \
     --dart-define="BACKEND_TLS_TRUST_PEM_BASE64=$public_cert"
   ```

## Percurso

1. Selecione o CA de teste. Até o início, abra **Chapas e inscrições** para
   conferir as candidaturas. No horário de início, o backend publica o
   manifesto, que fixa a ordem das chapas, a opção Nulo e as chaves públicas.
2. Abra a eleição publicada em **CA → Eleições**. Três contas elegíveis votam
   **Aurora**, **Aurora** e **Horizonte**. Cada eleitor pode guardar o recibo.
3. Após o fim, abra **Quadro de votos** para consultar as cédulas e o estado
   da apuração. O backend encerra o quadro e entrega sua contribuição.
   Entre nas contas da comissão e das chapas nas instalações que geraram as
   chaves. O app envia as contribuições em segundo plano.
4. Quando todas forem aceitas, o resultado mostra Aurora 2, Horizonte 1
   e Nulo 0. Em **Auditar apuração**, baixe a versão final, interrompa o
   acesso ao backend e use **Verificar cópia local**. Na data de posse,
   confira a gestão eleita e o novo prazo em **CA → Gestão**.
5. Para demonstrar o reinício, conduza outra eleição com empate na primeira
   posição ou apenas votos nulos. Confira o resultado da primeira e procure
   no catálogo a nova eleição, com uma nova janela de candidaturas.

Uma segunda cédula da mesma conta é recusada pelo backend. A suíte de
integração exercita essa recusa e a recuperação do recibo após reenvio. O teste
do auditor no app também confere a recusa de uma cópia com cédula adulterada.
Use cópias de evidência para demonstrar adulterações e preserve o pleito
original como referência.

## Verificação e pacote

```bash
cd backend
cargo test --lib --test integration --test bdd_step_registry --features test-support --locked
cd ../mobile
flutter test --no-pub test/src/modules/elections
```

O teste de auditoria do Flutter usa OpenSSL no host para verificar os vetores
públicos com RSA-PSS. O Android usa o verificador do dispositivo. Recibos
independentes comprovam o prefixo que cobrem. A avaliação de completude do
quadro exige uma referência externa ao encerramento.

Da raiz do checkout, com o relatório de até dez páginas revisado pela equipe,
monte o arquivo de entrega:

```bash
python3 deploy/elections/package_demo.py \
  --report /caminho/relatorio.pdf \
  --output /caminho/capp-eleicao-segura.zip
```

O pacote inclui o código e dependências fixadas, os roteiros e os vetores.
Regenere `mobile/lib/firebase_options.dart` e `google-services.json` no
projeto Firebase de teste antes de compilar a cópia extraída. Use as
credenciais e chaves privadas da instalação à parte.
