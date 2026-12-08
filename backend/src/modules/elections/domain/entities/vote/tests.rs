//! Regras de aceite, reconstituição e repetição de um voto.

use uuid::Uuid;

use super::*;
use crate::modules::elections::{
    domain::{
        counts::VoterCount,
        entities::{ballot::SignedBallot, election::ElectionTransition},
    },
    test_support,
};

#[test]
fn first_acceptance_binds_key_without_prior_registration_in_both_modalities() {
    for mode in [ElectionModality::Identified, ElectionModality::Confidential] {
        let election = test_support::opened(mode);
        let vote = Vote::try_accept(
            &election,
            VoteKey::new(test_support::eid(), test_support::account(50)),
            test_support::ballot(mode, 'e'),
            test_support::at(20, 11),
        )
        .unwrap();
        assert_eq!(
            vote.key(),
            VoteKey::new(test_support::eid(), test_support::account(50))
        );
        assert_eq!(
            vote.accepted_ballot().ballot().account_id(),
            test_support::account(50)
        );
        assert_eq!(vote.accepted_ballot().ballot().public_key(), b"a");
        assert_eq!(vote.accepted_at(), test_support::at(20, 11));
    }
}

#[test]
fn identified_participation_preserves_the_elector_choice_association() {
    let election = test_support::opened(ElectionModality::Identified);
    let vote = Vote::try_accept(
        &election,
        VoteKey::new(test_support::eid(), test_support::account(50)),
        test_support::ballot(ElectionModality::Identified, 'e'),
        test_support::at(20, 11),
    )
    .unwrap();
    assert_eq!(
        vote.accepted_ballot().ballot().content(),
        &BallotContent::Identified(test_support::option(30))
    );
    assert_eq!(vote.key().account_id(), test_support::account(50));
}

#[test]
fn changed_content_does_not_create_a_second_vote() {
    let mode = ElectionModality::Identified;
    let election = test_support::opened(mode);
    let vote = Vote::try_accept(
        &election,
        VoteKey::new(test_support::eid(), test_support::account(50)),
        test_support::ballot(mode, 'e'),
        test_support::at(20, 11),
    )
    .unwrap();
    assert_eq!(
        vote.retry(vote.key(), &test_support::ballot(mode, 'a')),
        Err(VoteError::AlreadyParticipated)
    );
    assert_ne!(
        vote.key(),
        VoteKey::new(test_support::eid(), test_support::account(51))
    );
    assert_ne!(
        vote.key(),
        VoteKey::new(
            ElectionId::try_from_uuid(Uuid::from_u128(2)).unwrap(),
            test_support::account(50)
        )
    );
}

#[test]
fn retry_and_historical_reconstitution_work_after_closure_or_cancellation() {
    for mode in [ElectionModality::Identified, ElectionModality::Confidential] {
        let mut election = test_support::opened(mode);
        let original = test_support::ballot(mode, 'e');
        let vote = Vote::try_accept(
            &election,
            VoteKey::new(test_support::eid(), test_support::account(50)),
            original.clone(),
            test_support::at(20, 11),
        )
        .unwrap();
        election
            .advance(ElectionTransition::Close {
                closed_at: test_support::at(20, 18),
                voter_count: VoterCount::try_new(1).unwrap(),
            })
            .unwrap();
        assert_eq!(vote.retry(vote.key(), &original), Ok(&vote));
        assert_eq!(
            Vote::try_reconstitute(
                &election,
                VoteKey::new(test_support::eid(), test_support::account(50)),
                original.clone(),
                test_support::at(20, 11)
            )
            .unwrap(),
            vote
        );
        assert_eq!(
            Vote::try_accept(
                &election,
                VoteKey::new(test_support::eid(), test_support::account(51)),
                original.clone(),
                test_support::at(20, 11)
            ),
            Err(VoteError::ElectionNotOpen)
        );
        election
            .advance(ElectionTransition::Cancel {
                requested_by: test_support::actor(),
                cancelled_at: test_support::at(20, 19),
                reason: "Cancelamento".to_owned(),
            })
            .unwrap();
        assert_eq!(vote.retry(vote.key(), &original), Ok(&vote));
        assert_eq!(
            Vote::try_reconstitute(
                &election,
                VoteKey::new(test_support::eid(), test_support::account(50)),
                original,
                test_support::at(20, 11)
            )
            .unwrap(),
            vote
        );
    }
}

#[test]
fn retry_uses_payload_hash_rather_than_randomized_pss_signature() {
    let mode = ElectionModality::Identified;
    let election = test_support::opened(mode);
    let original = test_support::ballot(mode, 'e');
    let vote = Vote::try_accept(
        &election,
        VoteKey::new(test_support::eid(), test_support::account(50)),
        original.clone(),
        test_support::at(20, 11),
    )
    .unwrap();
    // A porta afirma duas assinaturas válidas do mesmo payload canônico.
    let original = original.ballot();
    let resigned = SignedBallot::new(
        original.election_id(),
        original.account_id(),
        original.public_key().to_vec(),
        test_support::decoded("Yw"),
        original.content().clone(),
    );
    let verified = VerifiedBallot::from_verified_parts(resigned, test_support::fp('e'));
    assert_eq!(vote.retry(vote.key(), &verified), Ok(&vote));
}

#[test]
fn accepts_and_recovers_only_the_vote_for_the_authenticated_account_and_election() {
    let mode = ElectionModality::Identified;
    let election = test_support::opened(mode);
    let original = test_support::ballot(mode, 'e');
    let vote = Vote::try_accept(
        &election,
        VoteKey::new(test_support::eid(), test_support::account(50)),
        original.clone(),
        test_support::at(20, 11),
    )
    .unwrap();
    let other_election = ElectionId::try_from_uuid(Uuid::from_u128(2)).unwrap();
    for other_key in [
        VoteKey::new(test_support::eid(), test_support::account(51)),
        VoteKey::new(other_election, test_support::account(50)),
    ] {
        assert_eq!(
            vote.retry(other_key, &original),
            Err(VoteError::IdentityMismatch)
        );
        assert_eq!(
            Vote::try_accept(
                &election,
                other_key,
                original.clone(),
                test_support::at(20, 11)
            ),
            Err(VoteError::IdentityMismatch)
        );
    }

    let signed = original.ballot();
    for (election_id, account_id) in [
        (test_support::eid(), test_support::account(51)),
        (other_election, test_support::account(50)),
    ] {
        let other = SignedBallot::new(
            election_id,
            account_id,
            signed.public_key().to_vec(),
            signed.signature().to_vec(),
            signed.content().clone(),
        );
        let other = VerifiedBallot::from_verified_parts(other, test_support::fp('e'));
        assert_eq!(
            vote.retry(vote.key(), &other),
            Err(VoteError::IdentityMismatch)
        );
        assert_eq!(
            Vote::try_accept(&election, vote.key(), other, test_support::at(20, 11)),
            Err(VoteError::IdentityMismatch)
        );
    }
}

#[test]
fn new_acceptance_respects_actual_opening_and_half_open_interval() {
    for mode in [ElectionModality::Identified, ElectionModality::Confidential] {
        let mut election = test_support::configured(mode);
        let half_second = chrono::TimeDelta::milliseconds(500);
        let opened_at = test_support::at(20, 11) + half_second;
        election
            .advance(ElectionTransition::Open { opened_at })
            .unwrap();
        for time in [
            test_support::at(20, 11),
            test_support::at(20, 18),
            test_support::at(20, 18) + half_second,
        ] {
            assert_eq!(
                Vote::try_accept(
                    &election,
                    VoteKey::new(test_support::eid(), test_support::account(50)),
                    test_support::ballot(mode, 'e'),
                    time
                ),
                Err(VoteError::InvalidAcceptanceTime)
            );
        }
        for time in [opened_at, test_support::at(20, 18) - half_second] {
            assert!(
                Vote::try_accept(
                    &election,
                    VoteKey::new(test_support::eid(), test_support::account(50)),
                    test_support::ballot(mode, 'e'),
                    time,
                )
                .is_ok()
            );
        }
    }
}

#[test]
fn historical_acceptance_cannot_be_added_after_cancellation() {
    let mode = ElectionModality::Identified;
    let mut election = test_support::opened(mode);
    election
        .advance(ElectionTransition::Cancel {
            requested_by: test_support::actor(),
            cancelled_at: test_support::at(20, 12),
            reason: "Cancelamento".to_owned(),
        })
        .unwrap();
    assert_eq!(
        Vote::try_reconstitute(
            &election,
            VoteKey::new(test_support::eid(), test_support::account(50)),
            test_support::ballot(mode, 'e'),
            test_support::at(20, 13)
        ),
        Err(VoteError::InvalidAcceptanceTime)
    );
}

#[test]
fn receipt_indices_follow_profile_limits() {
    for index in [0, 100001] {
        assert_eq!(
            Receipt::try_new(
                test_support::eid(),
                test_support::fp('b'),
                test_support::fp('e'),
                index,
                test_support::fp('c'),
                test_support::decoded("Yg")
            ),
            Err(InvalidReceiptIndex)
        );
    }
    assert!(
        Receipt::try_new(
            test_support::eid(),
            test_support::fp('b'),
            test_support::fp('e'),
            100000,
            test_support::fp('c'),
            test_support::decoded("Yg")
        )
        .is_ok()
    );
}
