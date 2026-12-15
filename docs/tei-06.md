# TEIRESIAS 6. Type-aware acquisition

Study topics follow the 1982 print section IDs. Examples concern a fictional library sorter.

## 6-1 Define the expansion problem

Adding a value to an existing slot is different from adding a slot that no rule previously read.

## 6-2 Use descriptions to guide edits

Keep instructions for accepting new rack types with the schema, not scattered through the console interface.

## 6-3 Recognize an unfamiliar symbol

When “archival-flat” first appears, decide which value family it belongs to before treating it as a destination.

## 6-4 Separate sources of ambiguity

A new term could be misspelled, a synonym, or a genuinely new concept. Search existing aliases before creating an identity.

## 6-5 Use a structured acquisition path

Ask for type, required attributes and relationships in that order; reject incomplete entries before they reach the live rules.

## 6-6 Review the key design constraints

An editor needs to know how words, relationships and stored entries fit together, not just their display names.

### 6-6.1 Manage vocabulary explicitly

Keep stable identifiers such as rack-flat and separate display labels, allowing “map shelf” to change without rewriting rules.

### 6-6.2 Describe a representation with schemata

A shelf schema records expected slots and relations. A shelf instance records that shelf 14 is 85 cm wide.

### 6-6.3 Check every typed position

Reject “oversized” in a numerical width slot; accept it as a classification only when a type and predicate allow it.

### 6-6.4 Preserve invariants on edits

Deleting a shelf type should not leave its instances dangling. Refuse or stage a linked migration rather than changing one table silently.

### 6-6.5 Keep the checks layered

Validate syntax, then types, then cross-record constraints; an integer width can still conflict with a model's permitted range.

## 6-7 Trace the addition of values

Replay an addition to a set of permitted states, noting which validation and storage operations actually ran.

### 6-7.1 Add a new identity safely

Create a new type of box only after checking uniqueness and recording its parent category; do not merge by spelling resemblance.

### 6-7.2 Extend a controlled set of storage locations

When “reading-room” is added as a shelf-zone value, verify that queries still distinguish zones from individual shelves.

## 6-8 Organize descriptions of representations

Store common constraints once, then layer specializations such as the distinct fields on mobile racks.

### 6-8.1 Build a schema hierarchy

All transport containers have capacity; insulated containers add material constraints. Ensure specialized entries still satisfy inherited capacity requirements.

### 6-8.2 Group schema responsibilities

Represent identification, geometry and booking separately so an availability edit cannot accidentally change physical identity.

### 6-8.3 Name slots and assign their handlers

Let a width handler normalize units and report validation errors; do not make the generic editor infer units from arbitrary strings.

## 6-9 Put representation metadata to work

Use the same slot definition when entering, checking or retrieving a cart to avoid three incompatible widget-specific interpretations.

### 6-9.1 Guide entry of a new instance

A rack-instance prompt knows to ask for a shelf count, while a tote-instance prompt asks for internal volume.

### 6-9.2 Choose the network entry point

Start from a known parent type and traverse eligible extensions; a global name-only lookup can land on the wrong local definition.

### 6-9.3 Control retrieval and persistence

Map a typed field to its persistent representation and check round-trip preservation before migrating records.

## 6-10 Trace the addition of an attribute

Adding a foldable flag requires a definition, defaults, fixture updates and an explicit answer for old snapshots.

### 6-10.1 Interpret the recorded edit

If an old fixture behaves differently, compare the schema migration with the newly inferred default instead of blaming the UI.

## 6-11 Describe the schema machinery itself

A schema can describe what counts as a valid slot declaration just as a rack schema describes rack entries.

### 6-11.1 Introduce a schema for schemata

Require each proposed slot descriptor to declare a value type and cardinality. Keep a small validated bootstrap convention to stop regress.

## 6-12 Trace construction of a schema network

Add a new library branch schema and link it to only the common catalog features it inherits.

### 6-12.1 Read the network trace skeptically

A new edge should have a reason: inspect whether it marks subtype, indexing key or a migration dependency.

## 6-13 Distinguish dimensions of a knowledge level

A fact can be more detailed without being less general; compare the information exposed by two descriptions independently.

### 6-13.1 Choose how much detail to retain

“Narrow entry” suffices for display but a measured clearance is needed for reproducible fit tests.

### 6-13.2 Choose where a description applies

A measurement procedure for all carts is general even if it logs millimeters rather than centimeters.

### 6-13.3 Assess which changes propagate

A change to a shared slot policy can affect all types using it; first run fixtures for both specialized and generic containers.

## 6-14 Respect limits of representation self-description

A typed schema can reject malformed entries but does not prove that all catalog policies are correctly modeled.

## 6-15 Extend acquisition deliberately

Prioritize better diagnostics separately from deeper changes to the underlying language.

### 6-15.1 Small practical extensions

Provide a read-only preview showing how the new slot will be serialized before committing the edit.

### 6-15.2 Larger representational extensions

When slot types need constraints across multiple instances, choose a formal way to express them instead of adding opaque handler exceptions.

## 6-16 Review what the approach buys

Compare edit safety and operator burden on the same fixture; a typing system may improve one while adding to the other.

### 6-16.1 Review the main distinctions

A new instance, a new allowed value, a new attribute and a new schema each require different migration and test evidence.

### 6-16.2 Summarize the demonstrated capabilities

The key demonstration is guided extension within a modeled vocabulary. It does not amount to independent discovery of every missing category.

## Review Q&A

**Why is a schema not just a form?** Its types and relationships should survive different entry screens, and should constrain both persistence and later reasoning.
