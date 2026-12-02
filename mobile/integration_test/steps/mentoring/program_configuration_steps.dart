/// A configuração do programa de apadrinhamento (§ 9.4 e § 9.6) define a
/// estratégia, os padrinhos por calouro e o alcance entre cursos.
///
/// O mesmo comportamento é automatizado no backend contra o PostgreSQL real e
/// verificado no mobile por testes de widget e de serviço da tela de
/// configuração (`test/src/modules/mentorship`). Os cenários continuam com
/// `@pending_mobile` porque o runner de integração ainda não dispõe de backend
/// e de sessão para conduzir o aplicativo ponta a ponta. Cada ação usa
/// [pendingStep] e falha explicitamente se executada; a pendência será removida
/// quando o app puder ser exercitado com um backend de teste.
library;

import '../../support/step_registry.dart';

/// Expressões pendentes consumidas pelo registro global dos cenários.
final programConfigurationSteps = <StepDefinition>[
  pendingStep(r'^ele define a estratégia ativa como "([^"]*)"$'),
  pendingStep(r'^ele define o máximo de padrinhos por calouro como (-?\d+)$'),
  pendingStep(r'^ele define que o programa aceita veteranos de outros cursos$'),
  pendingStep(
    r'^ele define que o programa só aceita veteranos dos cursos '
    r'representados pelo CA$',
  ),
  pendingStep(r'^tenta alterar a configuração do programa$'),
  pendingStep(r'^tenta consultar a configuração do programa$'),
  pendingStep(r'^a configuração do programa registra a estratégia "([^"]*)"$'),
  pendingStep(
    r'^a configuração do programa registra o máximo de padrinhos por calouro '
    r'como (\d+)$',
  ),
  pendingStep(
    r'^a configuração do programa registra que aceita veteranos de outros '
    r'cursos$',
  ),
  pendingStep(
    r'^a configuração do programa registra que aceita apenas veteranos dos '
    r'cursos representados$',
  ),
  pendingStep(
    r'^a configuração é recusada porque a estratégia ainda não está '
    r'disponível$',
  ),
  pendingStep(r'^a configuração é recusada por ser inválida$'),
  pendingStep(
    r'^a alteração é recusada por falta de permissão no CA do programa$',
  ),
  pendingStep(
    r'^a consulta é recusada por falta de permissão no CA do programa$',
  ),
  pendingStep(r'^a configuração do programa permanece inalterada$'),
  pendingStep(
    r'^o gestor é informado de que os participantes e vínculos existentes '
    r'não são alterados$',
  ),
  pendingStep(r'^um veterano de outro curso pode se inscrever como padrinho$'),
  pendingStep(
    r'^um veterano de outro curso não pode se inscrever como padrinho$',
  ),
  pendingStep(
    r'^um veterano de um curso representado pelo CA pode se inscrever como '
    r'padrinho$',
  ),
];
