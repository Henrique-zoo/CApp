//! Compatibilidade entre calendário, aceite de votos e acumulador ElGamal.

use crate::modules::elections::{
    domain::{
        cryptography::elgamal,
        entities::{
            ballot::BallotContent,
            election::{ElectionModality, ElectionPeriod},
            vote::{Vote, VoteKey},
        },
    },
    test_support,
};

#[test]
fn confidential_participation_contains_only_the_ciphertext_vector() {
    let election = test_support::opened(ElectionModality::Confidential);
    let vote = Vote::try_accept(
        &election,
        VoteKey::new(election.id(), test_support::account(50)),
        test_support::ballot(ElectionModality::Confidential, 'e'),
        test_support::at(20, 11),
    )
    .unwrap();
    match vote.accepted_ballot().ballot().content() {
        BallotContent::Confidential {
            manifest_hash,
            ciphertexts,
        } => {
            assert_eq!(manifest_hash, &test_support::fp('b'));
            assert_eq!(
                ciphertexts.option_ids(),
                &[test_support::option(30), test_support::option(0)]
            );
            let encrypted = ciphertexts.encrypted_ballot();
            let accumulator = elgamal::empty_accumulator(ciphertexts.option_ids().len()).unwrap();
            let accumulated = elgamal::accumulate_ballot(accumulator, encrypted).unwrap();

            assert_eq!(
                accumulated,
                [
                    *test_support::ciphertext(test_support::option(30), 2, 4).components(),
                    *test_support::ciphertext(test_support::option(0), 8, 16).components(),
                ]
            );
        }
        _ => panic!("Uma participação confidencial não pode conter escolha identificada"),
    }
}

#[test]
fn extension_preserves_historical_votes_and_accepts_new_votes_up_to_the_revised_end() {
    for mode in [ElectionModality::Identified, ElectionModality::Confidential] {
        let mut election = test_support::opened(mode);
        let original = Vote::try_accept(
            &election,
            VoteKey::new(election.id(), test_support::account(50)),
            test_support::ballot(mode, 'e'),
            test_support::at(20, 11),
        )
        .unwrap();
        election
            .change_schedule(
                ElectionPeriod::try_new(test_support::at(20, 10), test_support::at(20, 20))
                    .unwrap(),
                test_support::at(20, 12),
            )
            .unwrap();
        assert_eq!(
            Vote::try_reconstitute(
                &election,
                VoteKey::new(election.id(), test_support::account(50)),
                test_support::ballot(mode, 'e'),
                test_support::at(20, 11)
            ),
            Ok(original)
        );
        for time in [test_support::at(20, 12), test_support::at(20, 19)] {
            assert!(
                Vote::try_accept(
                    &election,
                    VoteKey::new(election.id(), test_support::account(50)),
                    test_support::ballot(mode, 'e'),
                    time
                )
                .is_ok()
            );
        }
    }
}
