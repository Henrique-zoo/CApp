/// Porta de acesso à configuração do programa de apadrinhamento (§ 9.4 e § 9.6).
library;

import '../models/mentorship_program.dart';
import '../models/program_configuration.dart';
import '../models/reconfiguration_effect.dart';

/// Contrato que a aplicação exige do armazenamento remoto do programa.
///
/// As implementações lançam `ProgramConfigurationFailure` para as recusas e
/// indisponibilidades que a interface sabe tratar.
abstract interface class ProgramConfigurationGateway {
  /// Lista os programas gerenciáveis no CA indicado.
  Future<List<MentorshipProgram>> listPrograms(String caId);

  /// Cria um programa em rascunho para o CA [caId].
  Future<MentorshipProgram> create(String caId, ProgramConfiguration config);

  /// Lê configuração e estado do programa.
  Future<MentorshipProgram> read(String programId);

  /// Substitui a configuração inteira e informa o efeito da mudança.
  Future<ConfiguredProgram> configure(
    String programId,
    ProgramConfiguration config,
  );

  /// Abre um programa em rascunho.
  Future<MentorshipProgram> open(String programId);

  /// Encerra um programa aberto.
  Future<MentorshipProgram> close(String programId);
}
