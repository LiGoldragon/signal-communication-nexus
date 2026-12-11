# Upgrades

## 0.6.5 — the composed greeting, on the train’s generator (fyy5, kbba)

Upgrade from 0.6.3: `Input::greeting()` now carries the canonical contract composed with `nexus::DIGEST`. Its digest changes from `5394480868522169780` to `-5795954317717250526`. The greeting and receipt keep their frame layout; mixed old and new peers refuse one another. Move the Nexus, its translator, and its ordinary and meta clients together. No Matrix migration is needed.

The branch-only 0.6.4 candidate (`06106ba`, never deployed) used Ethos Zero 41.0.1. This release uses the same Ethos Zero 41.0.0 (`ab7a180`) as nexus’s build dependency; regeneration is byte-identical to the candidate and reports no omitted digest edges. The remaining pins are unchanged from the candidate.

## 0.6.4 — branch-only candidate, not deployed (fyy5)

Ethos Zero 41.0.1 (`f7c5925`) now generates `Input`’s `signal::Contracted` implementation. It greets with the exported `DIGEST`: the canonical contract composed with `nexus::DIGEST`, rather than a hash of the authored file alone. Generation reports no omitted digest edges. The hand-written implementation and its source string `ETHOS` are removed.

The greeting digest moves from `5394480868522169780` to `-5795954317717250526`. The greeting and receipt keep their wire shape; an old peer and a new one refuse each other’s digest. The request and response types are unchanged. Move the Communication Nexus, its translator, and all ordinary and meta clients together. No Matrix upgrade is needed.

**Pins.** Signal 16.0.0 (`f8483cd`), nexus 0.17.0 (`7708f8f`), shared translator 0.13.0 (`ec49803`), translator-contract 0.4.0 (`2d7f0e5`), datom-codec 0.41.0 (`f95ddde`) and protos 0.37.0 (`e1d7e966`).

## 0.6.3 — on the restart pair (vtdy)

A repin alone: nexus moves to aaf1949, whose nexus-serving 0.10.1 reopens a socket a stopped pair left behind, and translator-contract to translator 86999b7, the revision whose serving (0.9.6) and client (0.7.2) take that nexus, so a consumer links one of each. The types, the digest and the wire form are unchanged.

## 0.6.2 — carried through the shared adapter (rs0z, with d827)

Under the new feature `translating`, `Input` is `translator_contract::Enveloping`, the call itself with its caller dropped, and `Output` is `translator_contract::Answered`, the answer as it came. The shared serving (translator-serving 0.9.3, translator-contract 0.2.0, c0bc2a8) asks them of every contract a translator names, and the orphan rule puts them here. Nothing else changes: not the types, the digest or the wire form.

## 0.6.1 — on nexus 0.15.0 (rs0z, with d827)

A repin alone: nexus moves from 0.14 (b2f872e) to 0.15.0 (2cfaf66), the release that declares the hand-written traits in Ethos (d827). This contract calls none of those traits, and its types, its digest and its wire form are unchanged. It lands after d827, whose nexus revision it is repinned to then.

## 0.6.0 — a file posted as a thread

`CommunicateFile.FileCommunication` is appended after `CommunicateInThread` (ip6l: a file reaches him as a thread). `FileCommunication.{ Communication FilePath }`: the communication is the thread's short root post, and `FilePath.String` is the absolute path of the Markdown file the Nexus reads and posts inside that thread, cut at each picture. It is answered by `CommunicatedFile.EventId`, the root's event id.

- `CommunicatedFile.EventId` is the third output, between `CommunicatedInThread` and `CommunicateRefused`, since Ethos Zero pairs each input with the output in its place; `CommunicateRefused` and `Unobserved` each move one place down.
- `Refusal` gains `Unloaded.{ FilePath Diagnostic }`, appended after `ThreadRoomChanged`: the file, or a picture it names, could not be read or is not a PNG, and nothing was posted. `Undrawn` now also covers a picture read from a file that could not be put on the homeserver.

**The contract digest moved,** and the wire form of `Input`, `Output` and `Refusal` changed, so the Nexus and its clients move together.

**Pins.** Those of 0.5.0.

## 0.5.0 — the Signal 13 set, and an unobserved call is its own output

The contract moves onto the set the train takes: signal 13.0.0 (`5864ab8`), nexus 0.14.0 (`b2f872e`), datom-codec 0.40.0 (`740e59c`) and protos 0.37.0 (`e1d7e96`), with Ethos Zero 36.0.0 (`e6081fc`) generating `src/generated/signal.rs` and build-base `a019d3d`. The graph holds one of each. The derive is `datom_codec::Compositional`.

- `nexus-exchange` no longer declares `LaneFailure`, so `Refusal.LaneFailed.LaneFailure` is removed, and the crate is now `nexus`, imported as `:nexus:[ Unobserved ]` (the leading colon is the 33.0.0 form for a crate import). The contract gains the output `Unobserved.Unobserved`, appended after `CommunicateRefused.Refusal`: `Unobserved.[ Unsubmitted Rejected.Rejection Unanswered ]`, as nexus 0.11.0 says a Signal answers it. `Unanswered` does not say whether the post was made. The inputs are unchanged.
- Canonical Datom text of a headed structure with a next layer keeps its elements beneath the head, two spaces in from where the head starts; the tests' expected texts are reprinted.

**The contract digest moved.** `ethos/signal.ethos` changed (the import, the output, the removed variant), and the greeting hashes its source, so a peer built before this release refuses the greeting with `ContractMismatch`. `Refusal` lost a variant and `Output` gained one, so the wire form of both changed. The Nexus and its clients move together.

To upgrade: take signal 13.0.0, nexus 0.14.0, datom-codec 0.40.0 and protos 0.37.0 with this release; match `Output::Unobserved(nexus::Unobserved)` where `Refusal::LaneFailed` was matched; derive `Compositional`; depend on `nexus` where `nexus-exchange` was depended on for `LaneFailure`.

**Pins.** Generated by Ethos Zero 36.0.0 (`e6081fc`); signal 13.0.0 (`5864ab8`), nexus 0.14.0 (`b2f872e`), datom-codec 0.40.0 (`740e59c`), protos 0.37.0 (`e1d7e96`), build-base `a019d3d`.

## 0.4.1 — continue an existing Matrix thread

`CommunicateInThread.ThreadCommunication` is appended beside the unchanged
`Communicate.Communication`. `ThreadCommunication.{ MatrixThread Communication }`
carries `MatrixThread.{ ThreadRoom ThreadRoot ReplyTo }`: the existing room,
thread root, and event replied to. It is answered by the appended
`CommunicatedInThread.EventId`. `Refusal` gains the payloadless appended variant
`ThreadRoomChanged`, for a continuation whose room is no longer the Nexus's
room.

**Pins.** Generated by Ethos Zero 32.2.2 (`ba38257`); the other pins are those
of 0.4.0.

## 0.4.0 — the machine posts to the living alone

`Refusal` gains two variants after `Unopened` (szc8: the machine acts on his account alone). `Unsurveyed.Failure`: who is in the room could not be read, and nothing was posted. `Overheard.⟦ Overhearer ⟧`: who could read the room besides the machine and the living, and nothing was posted; `Overhearer.[ Account.UserId Anyone ]` is an account joined or invited, or `Anyone` when the room lets anyone join it or read its history. `UserId.String` is a Matrix account, as `@name:server`. The wire form of `Refusal` changed, so the Nexus and its clients move together.

**Pins.** Generated by Ethos Zero 32.2.2 (`ba38257`); the other pins are those of 0.3.0.

## 0.3.0 — Markdown, and charts drawn as pictures

`Text` is Markdown, and a fenced `mermaid` block in it is drawn as a picture (mg88). `Refusal` gains `Undrawn.Failure`, between `Unopened` and `Unposted`: a chart could not be drawn and put on the homeserver, and nothing was posted. `Failure` gains `Unrendered.Diagnostic`: the renderer drew no picture. The wire form of `Refusal` and `Failure` changed, so the Nexus and its clients move together.

**Pins.** Generated by Ethos Zero 32.2.2 (`ba38257`); the other pins are those of 0.2.0.

## 0.2.0 — the target is the faculty name alone

The three-field address form `Address.{ Aspect Topic Model }` is removed (his word, m81l). The target is the faculty name alone, `Faculty.{ Role Domain }`: `Target.[ Faculty.{ Role Domain } Address.{ Aspect Topic Model } ]` became the struct `Faculty.{ Role Domain }`, and the types `Aspect`, `Topic`, `Model` and `Target` no longer exist.

`Communication.{ Target Subject Text }` is now `Communication.{ Faculty Subject Text }`, and `Refusal.Unchosen.Target` is now `Refusal.Unchosen.Faculty`.

**Wire form.** The wire form of `Communicate` and of `Unchosen` changed, so every client and the Nexus move together. A request reads `Communicate.{ { Code Communication } «The reset rule» «Reset.2 is published; it holds one question for you.» }` and a refusal reads `CommunicateRefused.Unchosen.{ Direction System }`.

**Pins.** Generated by Ethos Zero 32.2.2 (`ba38257`); the other pins are those of 0.1.0.

## 0.1.0 — the first contract: one thing communicated, answered by a post or a refusal

`Communicate.Communication` posts one thing communicated, `Communication.{ Target Subject Text }`, answered by `Communicated.EventId` or `CommunicateRefused.Refusal`.

**Pins.** Generated by Ethos Zero 32.2.2 (`ba38257`). signal 11.2.0 (`4f5cbb9`), datom-codec 0.33.1 (`09a0526`), protos 0.33.0 (`c93b598`), nexus-exchange 0.3.0 (nexus `a4bc011`), build-base `4c0fca6`.
