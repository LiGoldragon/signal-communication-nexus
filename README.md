# signal-communication-nexus

The Communication Nexus's ordinary wire contract: one thing communicated to the living, posted as one Matrix thread, answered by the homeserver's name for the post or by the refusal naming the step that failed.

Every type is generated from `ethos/signal.ethos` by Ethos Zero 54.0.0 into `src/generated/signal.rs`; the `generated` check regenerates it and refuses a committed file that differs. `ETHOS` is the authored source, and the generated `Greeting` on `Input` greets with the composed digest.

## Inputs

`Communicate.Communication`, `Communication.{ Faculty Subject Text }`: the faculty is the thread his words go back to, `Faculty.{ Role Domain }` as Flow names a faculty, the faculty name alone; the subject is what the thing communicated is about. The text is Markdown, posted as the formatted body his client shows; each fenced block whose language is `mermaid` is drawn as a picture and posted after it.

`CommunicateInThread.ThreadCommunication` posts another communication in an
existing Matrix thread. `ThreadCommunication.{ MatrixThread Communication }`
names that thread as `MatrixThread.{ ThreadRoom ThreadRoot ReplyTo }`: its room,
its thread root, and the event the new post replies to. `Communicate` is
unchanged and starts a new Matrix thread.

`CommunicateFile.FileCommunication` posts a file to him as a thread of its own.
`FileCommunication.{ Communication FilePath }`: the communication is the
thread's root, a short post saying what the thread is about; `FilePath` is the
absolute path of a Markdown file, which the Nexus reads as the same user. The
file's content follows inside the thread, cut at each picture: a fenced
`mermaid` block is drawn, and a Markdown image whose path is a local PNG,
absolute or relative to the file's directory, is put in its place. The file is
read and every picture drawn or read and put on the homeserver before the root
is posted.

```datom
Communicate.{ { Code Communication } «The reset rule» «Reset.2 is published; it holds one question for you.» }
CommunicateInThread.{ { !room:example.org $root:example.org $reply:example.org } { { Code Communication } «The reset rule» «One more detail.» } }
CommunicateFile.{ { { Code Communication } «The mautrix fit» «What Hermes uses, and how mautrix-go would fit.» } /home/li/notes/mautrix-fit.md }
```

## Thinking Machine references

`CommunicateReferenced.Communication`, `Reply.ReferencedReply` and
`CommunicateFileReferenced.FileCommunication` return, respectively,
`CommunicatedReferenced.MessageReference`, `Replied.MessageReference` and
`CommunicatedFileReferenced.MessageReference`. A reply takes
`ReferencedReply.{ MessageReference Communication }`. Copy the entire
reference; this interface does not expand prefixes or accept raw Matrix
IDs. An unissued reference is refused as
`CommunicateRefused.UnknownMessageReference.<reference>`. An issued
reference for a room no longer kept is refused as `ThreadRoomChanged`.

The original three operations retain their exact-ID inputs and receipts for
code that works with Matrix directly.

## Outputs

`Communicated.EventId` and `CommunicatedInThread.EventId` are the homeserver's
names for the new post; `CommunicatedFile.EventId` names the root of the file's
thread. `CommunicateRefused.Refusal`, with
`Refusal.[ Unconfigured Unchosen.Faculty Unsigned.Failure Unopened.Failure
Unsurveyed.Failure Overheard.⟦ Overhearer ⟧ Undrawn.Failure Unposted.Failure
Unrecorded.Diagnostic ThreadRoomChanged Unloaded.{ FilePath Diagnostic } UnknownMessageReference.MessageReference ]` and
`Failure.[ Unread.Diagnostic Unreached.Diagnostic Refused.{ HttpStatus ErrorCode }
Unintelligible.Diagnostic Unrendered.Diagnostic ]`; `ThreadRoomChanged` refuses
a continuation whose named room is no longer the Nexus's room. `Undrawn`
refuses a communication whose chart could not be drawn, or whose picture could
not be put on the homeserver, before anything is posted. `Unloaded` refuses a
file that could not be read, or a picture it names that could not be read or is
not a PNG, before anything is posted. Before anything is drawn or posted, the room's
members are read: `Unsurveyed` refuses when they cannot be, and `Overheard`
names who could read the room besides the machine and the living,
`Overhearer.[ UserId Anyone ]`: an account joined or invited, or
`Anyone` when the room lets anyone join it or read its history. The machine
posts to him alone. `Unobserved`, imported from `nexus` as `:nexus:[ Unobserved ]`, answers a call whose outcome the Nexus did not observe (`Unsubmitted`, `Rejection` or `Unanswered`); it is the contract's own output beside the refusal, and `Unanswered` does not say whether the post was made.

```datom
Communicated.$Yb8cR:example.org
CommunicatedInThread.$continued:example.org
CommunicatedFile.$root:example.org
CommunicateRefused.Unchosen.{ Direction System }
CommunicateRefused.Unposted.Refused.{ 429 M_LIMIT_EXCEEDED }
CommunicateRefused.Overheard.[ UserId.@outsider:example.org ]
CommunicateRefused.ThreadRoomChanged
CommunicateRefused.Unloaded.{ /home/li/notes/chart.png «not a PNG» }
Unobserved.Unanswered
```

The codec prints a bare symbol where a string has none of the characters that need guillemets (`$Yb8cR:example.org` reads and prints as `$Yb8cR:example.org`), and refuses that string in guillemets. It prints a headed structure with a next layer with its elements beneath the head, two spaces in from where the head starts (`Communicate.{\n  { Code Communication }\n  «The reset rule»\n  … }`); the compact and the canonical forms read to the same value.

## Features

`datom` adds the Datom Codec derives to every type, and carries `nexus/datom` and `signal/datom`. `tests/datom_contract.rs` runs under it.
