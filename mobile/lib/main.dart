/// Ponto de entrada e transferência da aplicação para a árvore Flutter.
///
/// Esta biblioteca conecta a inicialização da plataforma à composição do CApp.
/// Concentrar essa sequência em um único ponto evita que telas inicializem plugins
/// ou construam adaptadores enquanto são renderizadas.
///
/// ## Ordem de inicialização
///
/// 1. Prepara o binding Flutter, necessário aos plugins de plataforma.
/// 2. Aguarda o bootstrap do Firebase e a ativação de App Check.
/// 3. Aguarda AppDependencies, incluindo MSAL, e inicia sessão e consulta de prontidão.
/// 4. Entrega a composição já iniciada a AppRoot por meio de runApp.
///
/// Iniciar o acompanhamento não significa concluir a restauração. A árvore visual
/// é montada enquanto o controlador aguarda a autenticação e, se aplicável, o cache;
/// os estados publicados determinam qual interface pode ser apresentada.
///
/// ## Configuração e propriedade
///
/// BACKEND_BASE_URL é recebido por --dart-define. O padrão
/// https://10.0.2.2:8443 atende ao emulador Android; outros ambientes precisam
/// informar um endereço alcançável pelo dispositivo.
/// BACKEND_TLS_TRUST_PEM_BASE64 acrescenta o certificado público do backend
/// de demonstração às raízes confiáveis do transporte nativo.
/// MSAL_CLIENT_ID e MSAL_ANDROID_REDIRECT_URI também são recebidos por --dart-define
/// e são obrigatórios na composição Android atual. A URI precisa corresponder
/// ao registro Microsoft e ao filtro de redirecionamento do AndroidManifest.xml.
///
/// MENTORSHIP_PROGRAM_ID (ou, para criar o programa, MENTORSHIP_CA_ID) habilita
/// a aba de configuração do apadrinhamento; sem eles a aba não aparece. A
/// permissão continua sendo decidida pelo servidor.
///
/// MENTORSHIP_DEV_SESSION=true substitui a sessão institucional por uma tela de
/// login e-mail/senha para testar o apadrinhamento sem o Microsoft. Lança erro
/// em release; ver [MentorshipDevApp].
///
/// AppRoot assume o encerramento dos recursos da composição. Falhas anteriores
/// à montagem propagam ao chamador de main. A consulta inicial a /ready acontece
/// em paralelo à sessão e apenas informa disponibilidade. Não consulta /health
/// nem condiciona o acesso a uma sondagem; operações externas tratam suas falhas.
library;

import 'package:capp/src/src.dart';
import 'package:flutter/foundation.dart' show kReleaseMode;
import 'package:flutter/widgets.dart';

import 'bootstrap.dart';

/// Inicializa os serviços e transfere a composição para [AppRoot].
///
/// Prepara o binding Flutter, aguarda a inicialização do Firebase e MSAL, cria
/// [AppDependencies] e inicia o acompanhamento da sessão e a consulta de prontidão
/// antes de montar a interface, sem aguardar suas conclusões.
///
/// O retorno de `start()` não significa que a restauração ou a consulta inicial
/// terminaram. A interface observa os controladores para acompanhar os resultados.
///
/// Falhas de inicialização propagam antes da montagem da interface.
/// Após a montagem, [AppRoot] assume a solicitação de encerramento das
/// dependências quando for descartado ou receber outra composição.
///
/// O Future retornado representa apenas a inicialização. Sua conclusão
/// não corresponde ao fechamento do aplicativo nem ao descarte dos recursos.
Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();

  await initializeServices();

  final dependencies =
      await AppDependencies.create(
          backendBaseUrl: const String.fromEnvironment(
            'BACKEND_BASE_URL',
            defaultValue: 'https://10.0.2.2:8443',
          ),
          microsoftClientId: const String.fromEnvironment('MSAL_CLIENT_ID'),
          microsoftAndroidRedirectUri: const String.fromEnvironment(
            'MSAL_ANDROID_REDIRECT_URI',
          ),
        )
        ..start();

  const mentorshipProgramId = String.fromEnvironment('MENTORSHIP_PROGRAM_ID');
  const mentorshipCaId = String.fromEnvironment('MENTORSHIP_CA_ID');

  // Teste do apadrinhamento sem o login Microsoft. Nunca vale em release.
  if (const bool.fromEnvironment('MENTORSHIP_DEV_SESSION')) {
    if (kReleaseMode) {
      throw StateError('MENTORSHIP_DEV_SESSION não pode ser usado em release.');
    }
    runApp(
      MentorshipDevApp(
        signIn: dependencies.signInMentorshipDev,
        service: dependencies.programConfiguration,
        participation: dependencies.participation,
        pairing: dependencies.pairing,
        programId: mentorshipProgramId.isEmpty ? null : mentorshipProgramId,
        caId: mentorshipCaId.isEmpty ? null : mentorshipCaId,
      ),
    );
    return;
  }

  // Inicializa a interface Flutter.
  runApp(
    AppRoot(
      dependencies: dependencies,
      electionId: const String.fromEnvironment('ELECTION_ID'),
      manifestHash: const String.fromEnvironment('ELECTION_MANIFEST_SHA256'),
      academicCenterId: const String.fromEnvironment('ACADEMIC_CENTER_ID'),
      academicCenterName: const String.fromEnvironment('ACADEMIC_CENTER_NAME'),
      isCaManager: const bool.fromEnvironment('IS_CA_MANAGER'),
      canManageFaq: const bool.fromEnvironment('FAQ_CAN_MANAGE'),
      mentorshipProgramId: const String.fromEnvironment(
        'MENTORSHIP_PROGRAM_ID',
      ),
      mentorshipCaId: const String.fromEnvironment('MENTORSHIP_CA_ID'),
    ),
  );
}
