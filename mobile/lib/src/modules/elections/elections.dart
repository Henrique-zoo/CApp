/// Operações e modelos eleitorais consumidos por outros módulos do CApp.
library;

export 'application/election_summary.dart'
    show ElectionPreparation, ElectionSummary, ElectionSetupDraft;
export 'application/slate_registration.dart';
export 'application/voter_registration.dart'
    show VoterRegistration, VoterRegistrationFailure;
export 'application/voter_registration_service.dart'
    show VoterRegistrationService;
