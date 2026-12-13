//! The ordinary contract written as Datom text and read back, through its public API.
#![cfg(feature = "datom")]

use datom_codec::{Actualizing, Budget, Composing, Datomizable, Potential};
use nexus::{Rejection, Unobserved as NexusUnobserved};
use protos::{Protosizable, ReaderBudget, Textualizable};
use signal_communication_nexus::{
    Communication, Diagnostic, Domain, ErrorCode, EventId, Faculty, Failure, FileCommunication,
    FilePath, HttpStatus, InboxReplyReceipt, Input, MatrixThread, MessageReference, Output,
    Overhearer, ReferencedReply, Refusal, Refused_Data, ReplyTo, Role, SendReceipt, Subject, Text,
    ThreadCommunication, ThreadRoom, ThreadRoot, Unloaded_Data, UserId,
};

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
fn communicate_round_trips_through_text() {
    assert_canonical(
        "Communicate.{ { Code Communication } «The reset rule» «Reset.2 is published; it holds one question for you.» }",
        "Communicate.{\n  { Code Communication }\n  «The reset rule»\n  «Reset.2 is published; it holds one question for you.» }",
        &Input::Communicate(Communication {
            faculty: Faculty {
                role: Role("Code".into()),
                domain: Domain("Communication".into()),
            },
            subject: Subject("The reset rule".into()),
            text: Text("Reset.2 is published; it holds one question for you.".into()),
        }),
    );
}

#[test]
fn communicated_round_trips_through_text() {
    assert_canonical(
        "Communicated.«$Yb8cR:example.org»",
        "Communicated.$Yb8cR:example.org",
        &Output::Communicated(EventId("$Yb8cR:example.org".into())),
    );
}

#[test]
fn communicate_in_thread_round_trips_through_text() {
    assert_canonical(
        "CommunicateInThread.{ { «!room:example.org» «$root:example.org» «$reply:example.org» } { { Code Communication } «The reset rule» «One more detail.» } }",
        "CommunicateInThread.{\n  { !room:example.org $root:example.org $reply:example.org }\n  { { Code Communication }\n    «The reset rule»\n    «One more detail.» } }",
        &Input::CommunicateInThread(ThreadCommunication {
            matrix_thread: MatrixThread {
                thread_room: ThreadRoom("!room:example.org".into()),
                thread_root: ThreadRoot("$root:example.org".into()),
                reply_to: ReplyTo("$reply:example.org".into()),
            },
            communication: Communication {
                faculty: Faculty {
                    role: Role("Code".into()),
                    domain: Domain("Communication".into()),
                },
                subject: Subject("The reset rule".into()),
                text: Text("One more detail.".into()),
            },
        }),
    );
}

#[test]
fn communicated_in_thread_round_trips_through_text() {
    assert_canonical(
        "CommunicatedInThread.«$continued:example.org»",
        "CommunicatedInThread.$continued:example.org",
        &Output::CommunicatedInThread(EventId("$continued:example.org".into())),
    );
}

#[test]
fn communicate_file_round_trips_through_text() {
    assert_canonical(
        "CommunicateFile.{ { { Code Communication } «The mautrix fit» «What Hermes uses, and how mautrix-go would fit.» } «/home/li/notes/mautrix-fit.md» }",
        "CommunicateFile.{\n  { { Code Communication }\n    «The mautrix fit»\n    «What Hermes uses, and how mautrix-go would fit.» }\n  /home/li/notes/mautrix-fit.md }",
        &Input::CommunicateFile(FileCommunication {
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
        "CommunicatedFile.«$root:example.org»",
        "CommunicatedFile.$root:example.org",
        &Output::CommunicatedFile(EventId("$root:example.org".into())),
    );
}

#[test]
fn unloaded_refusal_round_trips_through_text() {
    assert_canonical(
        "CommunicateRefused.Unloaded.{ «/home/li/notes/chart.png» «not a PNG» }",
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
        ("Unobserved.Rejected.Unadmitted", Rejection::Unadmitted),
        ("Unobserved.Rejected.Undecodable", Rejection::Undecodable),
    ] {
        assert_round_trip(
            text,
            &Output::Unobserved(NexusUnobserved::Rejected(rejection)),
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
fn unposted_refused_round_trips_through_text() {
    assert_round_trip(
        "CommunicateRefused.Unposted.Refused.{ 429 M_LIMIT_EXCEEDED }",
        &Output::CommunicateRefused(Refusal::Unposted(Failure::Refused(Refused_Data {
            http_status: HttpStatus(429),
            error_code: ErrorCode("M_LIMIT_EXCEEDED".into()),
        }))),
    );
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
        "CommunicateRefused.Undrawn.Unrendered.«the chart did not parse»",
        &Output::CommunicateRefused(Refusal::Undrawn(Failure::Unrendered(Diagnostic(
            "the chart did not parse".into(),
        )))),
    );
}

#[test]
fn overheard_refusal_round_trips_through_text() {
    assert_canonical(
        "CommunicateRefused.Overheard.[ Account.«@outsider:example.org» Anyone ]",
        "CommunicateRefused.Overheard.[\n  Account.@outsider:example.org\n  Anyone ]",
        &Output::CommunicateRefused(Refusal::Overheard(vec![
            Overhearer::Account(UserId("@outsider:example.org".into())),
            Overhearer::Anyone,
        ])),
    );
}

#[test]
fn unsurveyed_refusal_round_trips_through_text() {
    assert_round_trip(
        "CommunicateRefused.Unsurveyed.Refused.{ 403 M_FORBIDDEN }",
        &Output::CommunicateRefused(Refusal::Unsurveyed(Failure::Refused(Refused_Data {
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
