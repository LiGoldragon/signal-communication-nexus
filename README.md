# signal-communication-nexus

The Communication Nexus's ordinary wire contract: one thing communicated to the living, posted as one Matrix thread, answered by the homeserver's name for the post or by the refusal naming the step that failed.

Every type is generated from `ethos/signal.ethos` by Ethos Zero 32.2.2 into `src/generated/signal.rs`; the `generated` check regenerates it and refuses a committed file that differs. `ETHOS` is the authored source, and `impl signal::Contracted for Input` greets with its digest.

## Inputs

`Communicate.Communication`, `Communication.{ Target Subject Text }`: the target is the thread his words go back to, `Faculty.{ Role Domain }` or the flow `Address.{ Aspect Topic Model }` as Flow names it; the subject is what the thing communicated is about.

```datom
Communicate.{ Address.{ Mind communication Opus } «The reset rule» «Reset.2 is published; it holds one question for you.» }
```

## Outputs

`Communicated.EventId` is the homeserver's name for the post. `CommunicateRefused.Refusal`, with `Refusal.[ Unconfigured Unchosen.Target Unsigned.Failure Unopened.Failure Unposted.Failure LaneFailed.LaneFailure Unrecorded.Diagnostic ]` and `Failure.[ Unread.Diagnostic Unreached.Diagnostic Refused.{ HttpStatus ErrorCode } Unintelligible.Diagnostic ]`. `LaneFailure` is imported from `nexus-exchange`.

```datom
Communicated.$Yb8cR:example.org
CommunicateRefused.Unchosen.Faculty.{ Direction Code }
CommunicateRefused.Unposted.Refused.{ 429 M_LIMIT_EXCEEDED }
```

The codec prints a bare symbol where a string has none of the characters that need guillemets (`«$Yb8cR:example.org»` reads and prints as `$Yb8cR:example.org`), and breaks a line that grows long; both forms read to the same value.

## Features

`datom` adds the Datom Codec derives to every type, and carries `nexus-exchange/datom` and `signal/datom`. `tests/datom_contract.rs` runs under it.
