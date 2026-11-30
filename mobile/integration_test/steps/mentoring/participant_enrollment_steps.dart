/// A inscrição no programa de apadrinhamento (§ 9.1) identifica o papel e valida
/// a elegibilidade da pessoa.
///
/// O comportamento é automatizado no backend contra o PostgreSQL real e deve
/// ser verificado no mobile por testes de widget e de serviço das telas de
/// participação e de participantes (`test/src/modules/mentorship`). Os cenários
/// continuam com `@pending_mobile` porque o runner de integração ainda não
/// dispõe de backend e de sessão para conduzir o aplicativo ponta a ponta. Cada
/// ação usa [pendingStep] e falha explicitamente se executada; a pendência será
/// removida quando o app puder ser exercitado com um backend de teste. As
/// expressões comuns com a configuração e o pareamento têm um único registro
/// compartilhado nos respectivos módulos.
library;

import '../../support/step_registry.dart';

/// Expressões pendentes consumidas pelo registro global dos cenários.
final participantEnrollmentSteps = <StepDefinition>[
  pendingStep(r'^que o programa está aberto para inscrições$'),
  pendingStep(r'^que o programa está (em rascunho|encerrado)$'),
  pendingStep(r'^que o CA representa o curso "([^"]*)"$'),
  pendingStep(
    r'^que o programa aceita apenas veteranos dos cursos representados pelo CA$',
  ),
  pendingStep(r'^que o programa aceita veteranos de outros cursos$'),
  pendingStep(
    r'^existe uma pessoa com verificação estudantil válida no curso "([^"]*)"$',
  ),
  pendingStep(r'^existe uma pessoa sem verificação estudantil válida$'),
  pendingStep(r'^essa pessoa está inscrita como "([^"]*)"$'),
  pendingStep(r'^existem um calouro e um veterano inscritos no programa$'),
  pendingStep(r'^essa pessoa se inscreve como "([^"]*)"$'),
  pendingStep(r'^essa pessoa sai do programa$'),
  pendingStep(r'^essa pessoa consulta os programas abertos do CA$'),
  pendingStep(r'^ele lista os participantes do programa$'),
  pendingStep(
    r'^ele lista os participantes do programa com o papel "([^"]*)"$',
  ),
  pendingStep(r'^tenta listar os participantes do programa$'),
  pendingStep(r'^ele retira o veterano do programa$'),
  pendingStep(r'^tenta retirar um participante do programa$'),
  pendingStep(r'^a inscrição é registrada como ativa com o papel "([^"]*)"$'),
  pendingStep(
    r'^o vínculo acadêmico da pessoa é registrado no curso "([^"]*)"$',
  ),
  pendingStep(
    r'^a inscrição é recusada porque o curso da pessoa não é aceito no programa$',
  ),
  pendingStep(
    r'^a inscrição é recusada porque a pessoa não tem verificação estudantil '
    r'válida$',
  ),
  pendingStep(
    r'^a inscrição é recusada porque o programa não está aceitando inscrições$',
  ),
  pendingStep(r'^a inscrição é recusada porque a pessoa já está inscrita$'),
  pendingStep(r'^nenhuma inscrição da pessoa é registrada$'),
  pendingStep(
    r'^continua existindo uma única inscrição da pessoa no programa$',
  ),
  pendingStep(r'^a inscrição da pessoa fica inativa e permanece no histórico$'),
  pendingStep(r'^a pessoa não consegue se inscrever novamente neste programa$'),
  pendingStep(r'^o programa aparece entre os programas abertos da pessoa$'),
  pendingStep(
    r'^a consulta é recusada porque a pessoa não tem verificação estudantil '
    r'válida$',
  ),
  pendingStep(r'^a lista traz o calouro e o veterano com o curso de cada um$'),
  pendingStep(r'^a lista traz somente participantes com o papel "([^"]*)"$'),
  pendingStep(
    r'^a inscrição do veterano fica inativa e permanece no histórico$',
  ),
  pendingStep(r'^a inscrição do calouro continua ativa$'),
  pendingStep(
    r'^a listagem é recusada por falta de permissão no CA do programa$',
  ),
  pendingStep(
    r'^a retirada é recusada por falta de permissão no CA do programa$',
  ),
  pendingStep(r'^as duas inscrições continuam ativas$'),
];
