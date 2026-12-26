//! The ordinary contract written as Datom text and read back, through its public API.
#![cfg(feature = "datom")]

use datom_codec::{Actualizing, Budget, Composing, Datomizable, Potential};
use nexus::{Rejection, Unobserved as NexusUnobserved};
use protos::{Protosizable, ReaderBudget, Textualizable};
use signal_communication_nexus::{
    AnswerStatus, Attachment, AttachmentKind, CallFailure, Communication, Diagnostic, Domain,
    DrawingFailure, ErrorCode, EventId, Faculty, FailedTool_Data, FileCommunication, FileName,
    FilePath, HttpStatus, InboxMessage, InboxReplyReceipt, Input, MatrixFailure, MessageReference,
    Output, Overhearer, PostFailure, ReferencedReply, Refusal, Refused_Data, Role, SavedFile,
    SecretFailure, SecretField, SecretReading_Data, SendReceipt, SigningFailure, Subject, Text,
    Unfinished_Data, Unkept_Data, Unloaded_Data, UserId,
};
use translator_contract::{ExitCode, StandardError};

fn text<T: Datomizable>(value: &T) -> String {
    value.datomize(Vec::new()).protosize().textualize()
}

fn read<T: Composing>(text: &str) -> T {
    let mut budget = Budget {
        remaining: 4096,
        reader: ReaderBudget::try_from(4096usize).unwrap(),
        depth: 0,
        maximum_depth: 64,
    };
    Potential::<T>::from(text)
        .actualize(&mut budget)
        .expect("read the datom text")
}

/// The text reads to the value, and the value prints as the canonical text,
/// which reads to the same value.
fn assert_canonical<T: Composing + Datomizable + PartialEq + std::fmt::Debug>(
    source: &str,
    canonical: &str,
    expected: &T,
) {
    assert_eq!(&read::<T>(source), expected);
    assert_eq!(text(expected), canonical);
    assert_eq!(&read::<T>(canonical), expected);
}

fn assert_round_trip<T: Composing + Datomizable + PartialEq + std::fmt::Debug>(
    source: &str,
    expected: &T,
) {
    assert_canonical(source, source, expected);
}

#[test]
fn inbox_reply_and_readback_name_the_faculty_and_the_handle() {
    let faculty = Faculty {
        role: Role("Direction".into()),
        domain: Domain("System".into()),
    };
    let reply = Input::ReplyToInbox(ReferencedReply {
        message_reference: MessageReference("minbound".into()),
        communication: Communication {
            faculty: faculty.clone(),
            subject: Subject("topic".into()),
            text: Text("words".into()),
        },
    });
    assert_eq!(
        read::<Input>("ReplyToInbox.{ minbound { { Direction System } topic words } }"),
        reply
    );
    assert_eq!(read::<Input>(&text(&reply)), reply);
    let verification = Input::VerifyInboxReply(InboxReplyReceipt {
        faculty,
        message_reference: MessageReference("mposted".into()),
    });
    assert_eq!(
        read::<Input>("VerifyInboxReply.{ { Direction System } mposted }"),
        verification
    );
    assert_eq!(read::<Input>(&text(&verification)), verification);
    assert_round_trip(
        "InboxReplyPosted.mposted",
        &Output::InboxReplyPosted(MessageReference("mposted".into())),
    );
}

#[test]
fn send_verification_round_trips_exact_short_references() {
    let faculty = Faculty {
        role: Role("Direction".into()),
        domain: Domain("System".into()),
    };
    for handle in ["0", "00", "a", "0a", "ma61cd10c"] {
        let reference = MessageReference(handle.into());
        let input = Input::VerifySend(SendReceipt {
            faculty: faculty.clone(),
            message_reference: reference.clone(),
        });
        assert_eq!(read::<Input>(&text(&input)), input);
        let output = Output::SendVerified(reference);
        assert_eq!(read::<Output>(&text(&output)), output);
    }
}

#[test]
fn communicate_file_round_trips_through_text() {
    assert_canonical(
        "CommunicateFileReferenced.{ { { Code Communication } «The mautrix fit» «What Hermes uses, and how mautrix-go would fit.» } /home/li/notes/mautrix-fit.md }",
        "CommunicateFileReferenced.{\n  { { Code Communication }\n    «The mautrix fit»\n    «What Hermes uses, and how mautrix-go would fit.» }\n  /home/li/notes/mautrix-fit.md }",
        &Input::CommunicateFileReferenced(FileCommunication {
            communication: Communication {
                faculty: Faculty {
                    role: Role("Code".into()),
                    domain: Domain("Communication".into()),
                },
                subject: Subject("The mautrix fit".into()),
                text: Text("What Hermes uses, and how mautrix-go would fit.".into()),
            },
            file_path: FilePath("/home/li/notes/mautrix-fit.md".into()),
        }),
    );
}

#[test]
fn communicated_file_round_trips_through_text() {
    assert_canonical(
        "CommunicatedFileReferenced.Ab-_",
        "CommunicatedFileReferenced.Ab-_",
        &Output::CommunicatedFileReferenced(MessageReference("Ab-_".into())),
    );
}

#[test]
fn unloaded_refusal_round_trips_through_text() {
    assert_canonical(
        "CommunicateRefused.Unloaded.{ /home/li/notes/chart.png «not a PNG» }",
        "CommunicateRefused.Unloaded.{ /home/li/notes/chart.png «not a PNG» }",
        &Output::CommunicateRefused(Refusal::Unloaded(Unloaded_Data {
            file_path: FilePath("/home/li/notes/chart.png".into()),
            diagnostic: Diagnostic("not a PNG".into()),
        })),
    );
}

#[test]
fn an_unsubmitted_communication_round_trips_as_unobserved() {
    assert_round_trip(
        "Unobserved.Unsubmitted",
        &Output::Unobserved(NexusUnobserved::Unsubmitted),
    );
}

#[test]
fn an_unanswered_communication_round_trips_as_unobserved() {
    assert_round_trip(
        "Unobserved.Unanswered",
        &Output::Unobserved(NexusUnobserved::Unanswered),
    );
}

#[test]
fn a_transport_rejection_round_trips_as_unobserved() {
    for (text, rejection) in [
        ("Unobserved.Rejection.Unadmitted", Rejection::Unadmitted),
        ("Unobserved.Rejection.Undecodable", Rejection::Undecodable),
    ] {
        assert_round_trip(
            text,
            &Output::Unobserved(NexusUnobserved::Rejection(rejection)),
        );
    }
}

#[test]
fn thread_room_changed_round_trips_through_text() {
    assert_round_trip(
        "CommunicateRefused.ThreadRoomChanged",
        &Output::CommunicateRefused(Refusal::ThreadRoomChanged),
    );
}

#[test]
fn unchosen_faculty_round_trips_through_text() {
    assert_round_trip(
        "CommunicateRefused.Unchosen.{ Direction System }",
        &Output::CommunicateRefused(Refusal::Unchosen(Faculty {
            role: Role("Direction".into()),
            domain: Domain("System".into()),
        })),
    );
}

#[test]
fn an_unfinished_post_says_what_is_up_and_what_the_next_one_came_to() {
    let refused = || {
        MatrixFailure::Refused(Refused_Data {
            http_status: HttpStatus(429),
            error_code: ErrorCode("M_LIMIT_EXCEEDED".into()),
        })
    };
    let first = || Some(MessageReference("Ab-_".into()));
    for (text, up, failure) in [
        (
            "CommunicateRefused.Unfinished.{ None Unposted.Refused.{ 429 M_LIMIT_EXCEEDED } }",
            None,
            PostFailure::Unposted(refused()),
        ),
        (
            "CommunicateRefused.Unfinished.{ Some.Ab-_ Unposted.Refused.{ 429 M_LIMIT_EXCEEDED } }",
            first(),
            PostFailure::Unposted(refused()),
        ),
        (
            "CommunicateRefused.Unfinished.{ None PerhapsPosted.Unreached.«no answer in time» }",
            None,
            PostFailure::PerhapsPosted(MatrixFailure::Unreached(Diagnostic(
                "no answer in time".into(),
            ))),
        ),
        (
            "CommunicateRefused.Unfinished.{ None Unkept.{ $root «disk full» } }",
            None,
            PostFailure::Unkept(Unkept_Data {
                event_id: EventId("$root".into()),
                diagnostic: Diagnostic("disk full".into()),
            }),
        ),
        (
            "CommunicateRefused.Unfinished.{ Some.Ab-_ Unobserved.Unanswered }",
            first(),
            PostFailure::Unobserved(NexusUnobserved::Unanswered),
        ),
    ] {
        let expected = &Output::CommunicateRefused(Refusal::Unfinished(Unfinished_Data {
            message_reference_option: up,
            post_failure: failure,
        }));
        assert_eq!(read::<Output>(text), *expected);
        assert_eq!(read::<Output>(&self::text(expected)), *expected);
    }
}

#[test]
fn an_inbox_message_names_what_he_sent_beside_his_words() {
    let message = |text: &str, attachment_option| {
        Output::InboxListed(vec![InboxMessage {
            message_reference: MessageReference("Ab-_".into()),
            subject: Subject("The plan".into()),
            text: Text(text.into()),
            attachment_option,
            answer_status: AnswerStatus::Unanswered,
        }])
    };
    let attachment = |attachment_kind, saved_file| {
        Some(Attachment {
            attachment_kind,
            file_name: FileName("IMG 1.jpg".into()),
            saved_file,
        })
    };
    for (text, expected) in [
        (
            "InboxListed.[ { Ab-_ «The plan» «Do it.» None Unanswered } ]",
            message("Do it.", None),
        ),
        (
            "InboxListed.[ { Ab-_ «The plan» «» Some.{ Audio «IMG 1.jpg» Unsaved } Unanswered } ]",
            message("", attachment(AttachmentKind::Audio, SavedFile::Unsaved)),
        ),
        (
            "InboxListed.[ { Ab-_ «The plan» «See this.» Some.{ Picture «IMG 1.jpg» FilePath./home/li/picture.jpg } Unanswered } ]",
            message(
                "See this.",
                attachment(
                    AttachmentKind::Picture,
                    SavedFile::FilePath(FilePath("/home/li/picture.jpg".into())),
                ),
            ),
        ),
    ] {
        assert_eq!(read::<Output>(text), expected);
        assert_eq!(read::<Output>(&self::text(&expected)), expected);
    }
}

#[test]
fn diagnostic_refusal_round_trips_through_text() {
    assert_round_trip(
        "CommunicateRefused.Unrecorded.«disk full»",
        &Output::CommunicateRefused(Refusal::Unrecorded(Diagnostic("disk full".into()))),
    );
}

#[test]
fn undrawn_refusal_round_trips_through_text() {
    assert_round_trip(
        "CommunicateRefused.Undrawn.CallFailure.FailedTool.{ 1 «the chart did not parse» }",
        &Output::CommunicateRefused(Refusal::Undrawn(DrawingFailure::CallFailure(
            CallFailure::FailedTool(FailedTool_Data {
                exit_code: ExitCode(1),
                standard_error: StandardError("the chart did not parse".into()),
            }),
        ))),
    );
}

#[test]
fn an_unsigned_refusal_names_the_field_and_never_what_the_reader_said() {
    for (text, secret_failure) in [
        (
            "CommunicateRefused.Unsigned.SecretReading.{ Secret Untuned }",
            SecretFailure::Untuned,
        ),
        (
            "CommunicateRefused.Unsigned.SecretReading.{ Secret ExitCode.2 }",
            SecretFailure::ExitCode(ExitCode(2)),
        ),
    ] {
        let expected = Output::CommunicateRefused(Refusal::Unsigned(
            SigningFailure::SecretReading(SecretReading_Data {
                secret_field: SecretField::Secret,
                secret_failure,
            }),
        ));
        assert_eq!(read::<Output>(text), expected);
        assert_eq!(read::<Output>(&self::text(&expected)), expected);
    }
}

#[test]
fn overheard_refusal_round_trips_through_text() {
    assert_canonical(
        "CommunicateRefused.Overheard.[ UserId.@outsider:example.org Anyone ]",
        "CommunicateRefused.Overheard.[\n  UserId.@outsider:example.org\n  Anyone ]",
        &Output::CommunicateRefused(Refusal::Overheard(vec![
            Overhearer::UserId(UserId("@outsider:example.org".into())),
            Overhearer::Anyone,
        ])),
    );
}

#[test]
fn unsurveyed_refusal_round_trips_through_text() {
    assert_round_trip(
        "CommunicateRefused.Unsurveyed.Refused.{ 403 M_FORBIDDEN }",
        &Output::CommunicateRefused(Refusal::Unsurveyed(MatrixFailure::Refused(Refused_Data {
            http_status: HttpStatus(403),
            error_code: ErrorCode("M_FORBIDDEN".into()),
        }))),
    );
}

#[test]
fn referenced_reply_and_receipt_round_trip_through_text() {
    use signal_communication_nexus::{MessageReference, ReferencedReply};

    let reference = MessageReference("m01ab23cd".into());
    assert_canonical(
        "Reply.{ m01ab23cd { { Code Communication } «The reset rule» Yes } }",
        "Reply.{\n  m01ab23cd\n  { { Code Communication }\n    «The reset rule»\n    Yes } }",
        &Input::Reply(ReferencedReply {
            message_reference: reference.clone(),
            communication: Communication {
                faculty: Faculty {
                    role: Role("Code".into()),
                    domain: Domain("Communication".into()),
                },
                subject: Subject("The reset rule".into()),
                text: Text("Yes".into()),
            },
        }),
    );
    assert_round_trip("Replied.m01ab23cd", &Output::Replied(reference));
    assert_round_trip(
        "CommunicateRefused.UnknownMessageReference.m01ab23c",
        &Output::CommunicateRefused(Refusal::UnknownMessageReference(MessageReference(
            "m01ab23c".into(),
        ))),
    );
}
