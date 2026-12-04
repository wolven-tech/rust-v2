# Ownership and Escalation Chart

Source item: affectUI Pro `components/agent-org-chart` (functional reference only; see README).

## Purpose
Shows who in a team owns which AI agents, who reports to whom, and where a request from an agent is waiting. People and agents sit in one hierarchy, so a reader can see span of control, which agent is blocked, and which person has to act. Use it as an overview of a mixed human and agent team. It shows that an agent asked for something; it does not carry out the approval itself.

## Data
| Field | Type | Meaning |
|---|---|---|
| `nodes` | Node[] | Everyone in the chart: people and agents. Identity is `id`; a line and an escalation refer to nodes by it, so ids must stay stable across updates. |
| `escalations` | Escalation[] | Open requests raised by agents. The set is controlled by the host. |
| `title` | string | Label in the summary bar. Default: "Org chart". |
| `on_approve` | (escalation: Escalation) => void | Enables an Approve action on the request in its person's card. |
| `on_reply` | (escalation: Escalation) => void | Enables a Reply action beside Approve. |
| `class_name` | string? | Extra class on the root. Lets the host supply its own colour variables. Not a behaviour input. |

Node:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Stable identity. |
| `kind` | "person" \| "agent" | Decides which fields apply. |
| `name` | string | Display name. |
| `parent` | string? | Id of whom it reports to: a manager for a person, the owner for an agent, or the agent a sub-agent runs under. Absent means top of the chart. |
| `role` | string? | Person only. Shown under the name. |
| `avatar` | image? | Person only. Without it, a generated pixel mark stands in. |
| `model` | { name, maker_logo? }? | Agent only. Model name, with the logo of its maker. |
| `tools` | { name, logo? }[]? | Agent only. Shown as a short row of marks, then an overflow count. |
| `status` | "working" \| "waiting" \| "idle"? | Agent state. Absent is treated as idle. |
| `task` | string? | Agent only. Short statement of current work. |
| `color` | string? | Accent for the node. Optional. |

Escalation:

| Field | Type | Meaning |
|---|---|---|
| `id` | string | Identity. A new request needs a new id. Reusing an id does not re-trigger the arrival behaviour. |
| `from` | node id | The agent raising the request. |
| `to` | node id? | The person it goes to. Default: the nearest person above the agent in the hierarchy. |
| `label` | string? | What the request is about. Shown with the request. |

## Anatomy
1. Summary bar: the `title`, then the count of people, then the count of agents working out of all agents, in that order.
2. Chart canvas: the cards arranged as a hierarchy, with a line from each node to the node it reports to. Lines start at a hollow dot on the child and end in an arrowhead at the parent.
3. Person card: avatar or pixel mark, name, role. If the person manages others, a line reads "Leads N people". If the person owns agents, a line reads "Owns N agents". Agents below the person are listed as their own cards, not inside this one.
4. Agent card: name, model name with maker mark, tool marks, current task when present, and a status word.
5. Request strip: attached to the person's card when an escalation is addressed to that person. Shows the requesting agent's name, the `label`, and the actions Approve and Reply when the host supplied handlers.

## States
Agent status:
- `working`: the status word is shown with a moving indicator. The indicator is a continuous motion and is disabled under reduced motion.
- `waiting`: the agent is blocked on a request. Its card carries the waiting word and a visible highlight, and the line to its person is marked as carrying a request.
- `idle`: static status word. No indicator.

Escalation lifecycle:
- New: the request travels from the agent up its line to the addressed person. The agent reads as `waiting` while the request is open.
- Open: the request strip shows on the person's card. The travelling indicator keeps moving on its line for as long as the request stays open.
- Resolved: the host removes the escalation from the set. The strip, the line highlight and the agent's waiting state are removed together, and the agent's status reverts to whatever the host supplies.
- Escalations whose `from` id or `to` id is not in `nodes` are not drawn. Nothing is thrown.

Person card:
- With no open request: plain.
- With an open request: the strip is present; Approve and Reply appear only if the handlers were supplied.

Empty chart: summary bar reads zero people and zero of zero agents working; no cards. Nodes whose `parent` does not exist are treated as top-level.

Cycles in `parent` links: not defined by the source behaviour; the implementer must break them without recursion failure and should document the chosen rule.

## Interactions
- Tab: one stop for the whole chart. Once focus is inside, arrow keys move between cards.
- Up or Down arrow (tree view): up to the card the current one reports to, or down to the first card below it.
- Left or Right arrow (tree view): the card beside it on the same level.
- Up or Down arrow (list view): the previous or next card in the flattened order.
- Left or Right arrow (list view): up to the card it reports to, or down to the first card below it.
- Home or End: the first or last card.
- Enter or Space on a card: opens its details. Closes them again if already open. When a request is in the card, focus moves directly to Approve.
- Tab inside open details: moves through Reply and Approve.
- Escape: closes the details and returns focus to the card.
- Pointer or focus on a card: the card lifts, its full chain up to the top is brought forward, and every other card fades back. Moving away restores all cards.
- Activating Approve calls `on_approve` with the escalation. Activating Reply calls `on_reply` with the escalation. The chart does not remove the escalation itself; the host does that.

## Accessibility
- Tree view: a tree with one tree item per card, each exposing its level and its position among siblings.
- List view: the same cards as a flat list in the same hierarchical order, with nesting exposed.
- Accessible name of each card contains: the name, the role or model, the status word or the owned-agent count, the tools in use, and the number of waiting requests if any.
- A new escalation is announced once, politely, naming the requesting agent, the addressee and the label. Removing an escalation is not announced.
- Focus indicator appears for keyboard focus only.
- Status is always given as a word, never by indicator alone.
- Approve and Reply are real controls inside the details, reachable by Tab.

## Responsive
- Wide container: a top-down tree. Each level sits in a row under its parent.
- Narrow container: falls back to an indented list with the same cards and the same connecting lines drawn as a left rail.
- Switch between the two is automatic based on whether the tree fits; the host does not choose.
- Card size stays constant across all states. Long names truncate with an ellipsis rather than wrapping the card taller.
- Phone width: no horizontal page overflow; the chart scrolls inside its own container if needed.
- Theme-aware: follows dark mode when an ancestor carries the dark class or the dark theme attribute.

## Motion (functional)
- On first render, cards appear one after another in hierarchy order, and each connecting line draws from child to parent.
- A new escalation travels up its line from the agent to the person: a moving highlight runs along the line, and the line is marked as carrying a request while the request is open.
- On arrival, one pulse goes out from the person's card and a one-time sheen crosses the request strip.
- Agents with `working` status show a repeating indicator. Working counts in the summary bar change with a short roll when they change.
- Hover or focus focus-dimming is immediate and reversible.
- Under reduced-motion preference: no movement at all. A new escalation is shown as its highlighted line and the request strip only.

## Composition hints
Card, avatar, tree with tree roles, list fallback, status word, tool mark row, dialog or disclosure for details, live region for announcements, button pair for Approve and Reply, connector layer that reads card positions from the layout.

## Acceptance checks
1. A person with two agents under them shows "Owns 2 agents"; the agents appear as child cards with lines to the person.
2. Adding an escalation from an agent to its person: the agent reads `waiting`, the request strip appears on the person's card, and one polite announcement names the agent, the person and the label.
3. Removing that escalation from the set removes the strip, clears the waiting state and the line highlight, and emits no announcement.
4. Escalation with no `to`: the request goes to the nearest person above the agent in the hierarchy. With no person above, it has no visible target and is not drawn.
5. Enter on a card with a request opens details with focus on Approve; Escape returns focus to the card.
6. Approve calls `on_approve` once per activation with the matching escalation; the chart keeps the request visible until the host removes it.
7. Arrow keys in tree view move up to the parent and down to the first child; Left and Right move across siblings.
8. Summary bar counts equal the number of people and the number of agents with `working` status out of all agents, and update when statuses change.
9. With an escalation whose `from` is unknown, no line or strip is drawn and no error is raised.
10. At phone width there is no horizontal page overflow and all cards stay readable.
11. Under reduced-motion preference the escalation shows as a highlighted line and the request strip with no moving elements.
