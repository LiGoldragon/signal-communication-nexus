# signal-communication-nexus

The Communication Nexus's ordinary wire contract: one thing communicated to the living, answered by the short reference of its first message or by the refusal naming the step that failed; and what he wrote back.

Every type is generated from `logos/signal.logos` by Logos Zero 55.0.0 into `src/generated/signal.rs`; the `generated` check regenerates it and refuses a committed file that differs. `LOGOS` is the authored source, and the generated `Greeting` on `Input` greets with the composed digest.

## Inputs

`CommunicateReferenced.Communication`, `Communication.{ Faculty Subject Text }`: the faculty is the thread his words go back to, `Faculty.{ Role Domain }` as Flow names a faculty, the faculty name alone; the subject is what the thing communicated is about. The text is Markdown, posted as the formatted body his client shows; each fenced block whose language is `mermaid` is drawn as a picture and posted after it.

`CommunicateFileReferenced.FileCommunication` posts a file to him as a thread
of its own. `FileCommunication.{ Communication FilePath }`: the communication
is the thread's root, a short post saying what the thread is about; `FilePath`
is the absolute path of a Markdown file, which the Nexus reads as the same
user. The file's content follows inside the thread, cut at each picture: a
fenced `mermaid` block is drawn, and a Markdown image whose path is a local
PNG, absolute or relative to the file's directory, is put in its place. The
file is read and every picture drawn or read and put on the homeserver before
the root is posted.

`Reply.ReferencedReply` and `ReplyToInbox.ReferencedReply`,
`ReferencedReply.{ MessageReference Communication }`, answer the message named,
in its thread. `StartThread.ThreadStart` opens a thread named by its subject,
and `PostInThread.ThreadPost` posts in one that the faculty opened.

`Inbox.{ Faculty MessageLimit }` answers `InboxListed.⟦ InboxMessage ⟧`,
`InboxMessage.{ MessageReference Subject Text Option<Attachment> AnswerStatus }`,
the newest first. The text is his own words alone. A picture, a voice message,
a video or a file that he sent is the
`Attachment.{ AttachmentKind FileName SavedFile }` beside them.

## Thinking Machine references

Every message is named by the short reference that the Nexus issued for it.
Copy the entire reference; this interface does not expand prefixes, and neither
takes nor gives a raw Matrix ID, but for the one event of an `Unkept` post,
which has no reference. An unissued reference is refused as
`CommunicateRefused.UnknownMessageReference.<reference>`. An issued
reference for a room no longer kept is refused as `ThreadRoomChanged`.

## Outputs

Each post answers with the reference of its first message:
`CommunicatedReferenced`, `Replied`, `InboxReplyPosted`,
`CommunicatedFileReferenced`, `ThreadStarted`, `ThreadPosted`. It is that answer
only when every message of it is up. `CommunicateRefused.Refusal` is any other
end; `logos/signal.logos` says of each what it means.

Nothing at all is posted for `Unconfigured`, `Held`, `Unchosen`, `Unsigned`,
`Unopened`, `Unsurveyed`, `Overheard`, `LivingAbsent`, `Undrawn`, `Unloaded`,
`Empty`, `ThreadRoomChanged`, `Unrecorded` and the unknown references. The room's
members are read once, before the first message goes up: `Overheard` names who
could read the room besides the machine and the living,
`Overhearer.[ UserId Anyone ]`, and `LivingAbsent` says that he is not in it.

`Unfinished.{ Option<MessageReference> PostFailure }` is a post that did not go
up whole. The reference is its first message where that is up; the failure is
what the message after the last one up came to, and the rest was not tried.
`PostFailure.[ Unposted.MatrixFailure PerhapsPosted.MatrixFailure Unkept.{ EventId Diagnostic } Unobserved ]`:
`Unposted` says that the message is not in the room, and so does
`Unobserved.Unsubmitted`. `PerhapsPosted` and `Unobserved.Unanswered` do not say
whether it is; `Unkept` is in the room, and the Nexus has no reference for it.

Each program the translator calls ends by name. `CallFailure` is one that gave
no answer: `Untuned` where the translator is tuned to none, `Unstarted`,
`Stopped` and `ProcessSignal` as the translator names them, and
`FailedTool.{ ExitCode StandardError }` for any exit code besides 0, with all it
said. `Unsigned.SecretReading.{ SecretField SecretFailure }` names what could
not be read of the credential's entry, and never what the reader said.

`Unobserved`, imported from `nexus` as `:nexus:[ Unobserved ]`, answers a call
whose outcome the Nexus did not observe (`Unsubmitted`, `Rejection` or
`Unanswered`) before anything was posted. A translator that had no answer of the
Nexus writes how it went instead: `Unsubmitted`, nothing was done, or
`Unanswered`, it is not known whether the post was made.

```datom
CommunicatedReferenced.Yb8c
CommunicatedFileReferenced.Ab-_
CommunicateRefused.Unchosen.{ Direction System }
CommunicateRefused.Unfinished.{ None Unposted.Refused.{ 429 M_LIMIT_EXCEEDED } }
CommunicateRefused.Unfinished.{ Some.Ab-_ PerhapsPosted.Unreached.«no answer in time» }
CommunicateRefused.Overheard.[ UserId.@outsider:example.org ]
CommunicateRefused.Unsigned.SecretReading.{ Secret ExitCode.2 }
CommunicateRefused.Undrawn.CallFailure.FailedTool.{ 1 «the chart did not parse» }
CommunicateRefused.ThreadRoomChanged
CommunicateRefused.Unloaded.{ /home/li/notes/chart.png «not a PNG» }
Unobserved.Unanswered
```

The codec prints a bare symbol where a string has none of the characters that need guillemets (`@outsider:example.org` reads and prints as `@outsider:example.org`), and refuses that string in guillemets. It prints a headed structure with a next layer with its elements beneath the head, two spaces in from where the head starts (`CommunicateReferenced.{\n  { Code Communication }\n  «The reset rule»\n  … }`); the compact and the canonical forms read to the same value.

## Features

`datom` adds the Datom Codec derives to every type, and carries `nexus/datom` and `signal/datom`. `tests/datom_contract.rs` runs under it.
