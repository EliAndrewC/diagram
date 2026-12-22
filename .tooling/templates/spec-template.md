# Feature Specification: [FEATURE NAME]

**Feature Branch**: `[###-feature-name]`

**Created**: [DATE]

**Status**: Draft

**Affects**: [comma-separated tags from .tooling/affects.json - e.g. hamlet, magistracy, tooling]

**Input**: User description: "$ARGUMENTS"

## User Scenarios & Testing *(mandatory)*

<!--
  IMPORTANT: User stories should be PRIORITIZED as user journeys ordered by importance.
  Each user story/journey must be INDEPENDENTLY TESTABLE - meaning if you implement just ONE of them,
  you should still have a viable MVP (Minimum Viable Product) that delivers value.

  Assign priorities (P1, P2, P3, etc.) to each story, where P1 is the most critical.
  Think of each story as a standalone slice of functionality that can be:
  - Developed independently
  - Tested independently
  - Deployed independently
  - Demonstrated to users independently
-->

### User Story 1 - [Brief Title] (Priority: P1)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently - e.g., "Can be fully tested by [specific action] and delivers [specific value]"]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]
2. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

### User Story 2 - [Brief Title] (Priority: P2)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

### User Story 3 - [Brief Title] (Priority: P3)

[Describe this user journey in plain language]

**Why this priority**: [Explain the value and why it has this priority level]

**Independent Test**: [Describe how this can be tested independently]

**Acceptance Scenarios**:

1. **Given** [initial state], **When** [action], **Then** [expected outcome]

---

[Add more user stories as needed, each with an assigned priority]

### Edge Cases

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right edge cases.
-->

- What happens when [boundary condition]?
- How does system handle [error scenario]?

## Requirements *(mandatory)*

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right functional requirements.
-->

### Functional Requirements

- **FR-001**: System MUST [specific capability, e.g., "allow users to create accounts"]
- **FR-002**: System MUST [specific capability, e.g., "validate email addresses"]
- **FR-003**: Users MUST be able to [key interaction, e.g., "reset their password"]
- **FR-004**: System MUST [data requirement, e.g., "persist user preferences"]
- **FR-005**: System MUST [behavior, e.g., "log all security events"]

*Example of marking unclear requirements:*

- **FR-006**: System MUST authenticate users via [NEEDS CLARIFICATION: auth method not specified - email/password, SSO, OAuth?]
- **FR-007**: System MUST retain user data for [NEEDS CLARIFICATION: retention period not specified]

### Key Entities *(include if feature involves data)*

- **[Entity 1]**: [What it represents, key attributes without implementation]
- **[Entity 2]**: [What it represents, relationships to other entities]

## Success Criteria *(mandatory)*

<!--
  ACTION REQUIRED: Define measurable success criteria.
  These must be technology-agnostic and measurable.
-->

### Measurable Outcomes

<!--
  A SPEED feature (the GM, 2026-10-18): "anytime we are trying to make things faster, it's always okay for maps to change,
  so long as the changes don't violate our research findings." Its criteria are the time (measured, before and after) and
  the rules holding (the cohort, the gate, the research claims); identical maps are not required. Nor are identical outputs
  of any port or change (`docs/process/feature-work/part-2.md`, the GM 2026-11-18): a criterion holds what works - the tests, the callers' reads,
  the research claims, the checks passing (a ported check still doing its job) - never bytes.
-->

- **SC-001**: [Measurable metric, e.g., "Users can complete account creation in under `2 minutes`"]
- **SC-002**: [Measurable metric, e.g., "System handles 1000 concurrent users without degradation"]
- **SC-003**: [User satisfaction metric, e.g., "`90%` of users successfully complete primary task on first attempt"]
- **SC-004**: [Business metric, e.g., "Reduce support tickets related to [X] by `50%`"]

## Decisions Recorded *(mandatory for any feature that changes what a map draws or states)*

<!--
  `docs/guidance/research/research-doctrine.md`, "WHAT THE RECORD IS FOR - the reader who will click on it"
  (GM 2026-08-26): the long-term goal is an interactive HTML map where a player clicks a feature
  and is told what it is, why it is there, and whether that is historically accurate, a deliberate
  deviation, or a guess. List EVERY rendering decision this feature makes - a glyph, a size, a
  placement rule, a distance, a density - with its class and where the record landed. The spec
  review (`docs/process/reviews/spec-fidelity-mode-2.md`) checks this table against the diff. Delete the section only for a
  feature that draws and states nothing (tooling, docs, tests).
-->

| Decision | Class (accurate / deviation / guess) | Why | Recorded at |
|---|---|---|---|
| [e.g. footplanks over every ditch >= `2 ft`] | [guess - the record is silent on whether a 2-shaku ditch was planked; the GM ruled] | [...] | [`research/questions/0084-plank-bridges-over-farm-ditches-itabashi.html` (the finding and, until a generator draws it, the specification - a pointer names the question's fragment, feature 301), comment at `waterfields/frame.py:FOOTPLANK_MIN_FT`] |

## Assumptions

<!--
  ACTION REQUIRED: The content in this section represents placeholders.
  Fill them out with the right assumptions based on reasonable defaults
  chosen when the feature description did not specify certain details.
-->

- [Assumption about target users, e.g., "Users have stable internet connectivity"]
- [Assumption about scope boundaries, e.g., "Mobile support is out of scope for v1"]
- [Assumption about data/environment, e.g., "Existing authentication system will be reused"]
- [Dependency on existing system/service, e.g., "Requires access to the existing user profile API"]
