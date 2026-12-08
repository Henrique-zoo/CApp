/// API pública dos componentes visuais compartilhados pelo aplicativo.
///
/// Disponibiliza componentes genéricos para a composição global e para
/// a apresentação dos módulos, sem expor seus caminhos internos.
///
/// AppHeader alinha a marca e os controles fornecidos pela composição.
/// WarningBox apresenta um aviso incorporado ao layout.
/// TemporaryWarning apresenta ocorrências por meio de um SnackBar temporário.
/// StatusBanner reserva espaço para progresso ou aviso, preservando a interface
/// abaixo dele e oferecendo nova tentativa quando um callback é fornecido.
/// AnimatedEllipsisText anima a pontuação de uma espera sem deslocar a mensagem.
///
/// Os componentes recebem dados de apresentação. A interpretação de falhas
/// e a produção das mensagens continuam pertencendo aos seus módulos.
///
/// Importar esta biblioteca apenas disponibiliza os tipos; não apresenta
/// avisos, registra observadores ou executa operações externas.
library;

export 'widgets/app_header.dart' show AppHeader;
export 'widgets/warning_box.dart' show WarningBox;
export 'widgets/temporary_warning.dart' show TemporaryWarning;
export 'widgets/status_banner.dart' show StatusBanner;
export 'widgets/animated_ellipsis_text.dart' show AnimatedEllipsisText;
