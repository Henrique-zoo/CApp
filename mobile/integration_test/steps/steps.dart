import '../support/step_registry.dart';
import 'academic_identity/academic_data_steps.dart';
import 'authentication/account_session_steps.dart';
import 'authentication/authentication_steps.dart';
import 'authentication/session_renewal_steps.dart';
import 'demands/demand_communication_steps.dart';
import 'demands/demand_creation_steps.dart';
import 'demands/demand_management_steps.dart';
import 'demands/demand_tracking_steps.dart';
import 'elections/tally_steps.dart';
import 'elections/voting_steps.dart';
import 'elections/election_management_steps.dart';
import 'events/event_browsing_steps.dart';
import 'events/event_capacity_steps.dart';
import 'events/event_management_steps.dart';
import 'faq/faq_consultation_steps.dart';
import 'governance/financial_accountability_steps.dart';
import 'governance/governance_consultation_steps.dart';
import 'governance/institutional_publication_steps.dart';
import 'management/ca_creation_steps.dart';
import 'management/default_roles_steps.dart';
import 'management/management_members_steps.dart';
import 'management/multi_ca_context_steps.dart';
import 'management/role_deletion_steps.dart';
import 'materials/material_organization_steps.dart';
import 'materials/material_publication_steps.dart';
import 'materials/material_viewing_steps.dart';
import 'mentoring/manual_pairing_steps.dart';
import 'mentoring/participant_enrollment_steps.dart';
import 'mentoring/participant_registration_steps.dart';
import 'mentoring/program_configuration_steps.dart';
import 'news/news_publication_steps.dart';
import 'news/news_viewing_steps.dart';
import 'occurrences/occurrence_registration_steps.dart';
import 'provisioning/profile_completion_steps.dart';
import 'provisioning/user_provisioning_steps.dart';
import 'shared/access_control_steps.dart';
import 'shared/navigation_steps.dart';
import 'shared/session_steps.dart';
import 'shared/shared_steps.dart';

final stepDefinitions = <StepDefinition>[
  ...accountSessionSteps,
  ...academicDataSteps,
  ...accessControlSteps,
  ...authenticationSteps,
  ...caCreationSteps,
  ...defaultRolesSteps,
  ...demandCommunicationSteps,
  ...demandCreationSteps,
  ...demandManagementSteps,
  ...demandTrackingSteps,
  ...eventBrowsingSteps,
  ...eventCapacitySteps,
  ...eventManagementSteps,
  ...faqConsultationSteps,
  ...financialAccountabilitySteps,
  ...governanceConsultationSteps,
  ...institutionalPublicationSteps,
  ...managementMembersSteps,
  ...manualPairingSteps,
  ...participantEnrollmentSteps,
  ...participantRegistrationSteps,
  ...materialOrganizationSteps,
  ...materialPublicationSteps,
  ...materialViewingSteps,
  ...multiCaContextSteps,
  ...navigationSteps,
  ...newsPublicationSteps,
  ...newsViewingSteps,
  ...occurrenceRegistrationSteps,
  ...programConfigurationSteps,
  ...roleDeletionSteps,
  ...sessionRenewalSteps,
  ...sessionSteps,
  ...sharedSteps,
  ...profileCompletionSteps,
  ...userProvisioningSteps,
  ...tallySteps,
  ...votingSteps,
  ...electionManagementSteps,
];
