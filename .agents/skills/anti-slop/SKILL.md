---
description: Create and review HelpdeskPro interfaces with a deliberate,
  product-specific visual language. Use this skill for frontend UI work
  to avoid generic AI-generated layouts and preserve usability,
  consistency, and accessibility.
name: anti-slop
---

# HelpdeskPro UI Design Skill

## Purpose

Design HelpdeskPro as a dependable IT helpdesk and asset-management
product used by requesters, IT support staff, and administrators.
Prioritize clarity, speed, trust, and consistency over decoration.

Avoid generic AI UI patterns: excessive cards, decorative gradients,
glowing effects, oversized headings, meaningless charts, arbitrary
icons, and repeated dashboard templates.

## Product context

HelpdeskPro supports: - Ticket creation, assignment, prioritization,
discussion, and resolution. - Ticket categories and status tracking. -
IT asset inventory, assignment, condition, location, and maintenance
history. - Requester, IT staff, and administrator workflows. -
Operational settings and activity history.

Design around real user tasks. Requesters need to report issues quickly.
IT staff need to triage and resolve them. Administrators need to
configure and monitor the system.

Do not invent features, data, business rules, or metrics that are not
supported by the requirements or existing implementation.

## 1. Core principles

### Task-first

-   Make the primary task obvious.
-   Put important information first.
-   Place actions near the data they affect.
-   Prefer clear labels over clever wording.
-   Remove elements that do not help users understand, decide, or act.

### Calm and professional

-   Use a restrained visual language suitable for a business
    application.
-   Prefer solid surfaces, subtle borders, and controlled contrast.
-   Use color to communicate meaning, not decorate empty space.
-   Avoid unnecessary gradients, neon glow, glassmorphism, animated
    backgrounds, and oversized shadows.
-   Do not make every section a separate card.

### Consistent

-   Reuse existing components, spacing, typography, colors, and
    interaction patterns.
-   Inspect related screens before introducing a new pattern.
-   Extend the existing design system instead of replacing it.
-   Do not create a different visual style for every page.

### Readable information density

-   Helpdesk screens contain tables, metadata, statuses, and
    descriptions.
-   Keep lists compact enough to scan without making them cramped.
-   Use alignment and spacing to establish hierarchy.
-   Do not hide important operational information behind unnecessary
    clicks.

## 2. Visual direction

### Color

Use the existing project palette. HelpdeskPro uses blue as a brand
accent, not as a color for every surface.

Semantic usage: - Primary blue: primary actions, active navigation, and
links. - Neutral surfaces: white or near-white in light mode; deep
neutral surfaces in dark mode. - Text: high-contrast neutral tones. -
Green: successful or healthy states. - Amber: pending attention or
approaching deadlines. - Red: failures, critical issues, and destructive
actions. - Informational blue: neutral guidance.

Rules: - Never communicate status through color alone; include text or
an icon. - Keep status colors consistent across tables, details,
filters, and dashboards. - Avoid multiple saturated colors in one
component without a semantic reason. - Do not introduce a new palette
without checking the current theme.

### Typography

-   Use the existing application font when configured.
-   Establish hierarchy for page titles, section titles, labels, body
    text, helper text, and metadata.
-   Keep body text comfortable to read.
-   Avoid oversized hero typography on operational screens.
-   Avoid uppercase text for long labels or paragraphs.
-   Use tabular numerals for IDs, dates, quantities, and durations where
    supported.

### Spacing and surfaces

-   Follow a consistent spacing scale.
-   Align page titles, toolbars, filters, tables, and content edges.
-   Keep forms compact but not cramped.
-   Group related fields by purpose.
-   Avoid excessive whitespace that pushes useful content below the
    fold.
-   Prefer subtle borders; use shadows only when elevation communicates
    layering.
-   Use cards only for meaningful independent groups.
-   Follow the existing corner-radius and component conventions.

## 3. Page patterns

### Application shell

-   Keep navigation predictable and stable.
-   Clearly indicate the active navigation item.
-   Keep product identity visible without letting the logo dominate.
-   Keep account actions and global utilities easy to find.
-   Maintain consistent content alignment and width.

### Page header

A page header may contain a concise title, useful contextual
description, primary action, and breadcrumbs when they help orientation.
Do not add decorative subtitles to every page.

### Tables and lists

-   Use clear column names and consistent alignment.
-   Keep row heights compact enough for scanning.
-   Make identifiers and primary values easy to locate.
-   Use badges only for meaningful statuses or categories.
-   Provide useful loading, empty, and error states.
-   Keep search and filters near the table they control.
-   On narrow screens, prioritize important columns and provide
    deliberate responsive behavior.
-   Do not replace a useful table with oversized cards without a
    usability reason.

### Forms

-   Use labels that describe the expected information.
-   Mark required and optional fields clearly.
-   Place validation messages beside the relevant field.
-   Preserve user input after validation errors.
-   Explain non-obvious constraints before submission.
-   Group fields logically.
-   Confirm consequential or destructive actions, not every routine
    action.
-   Keep submit and cancel actions predictable.

### Ticket details

Prioritize: 1. Ticket identifier and current status. 2. Subject and
issue description. 3. Requester and assigned staff. 4. Priority,
category, and related asset. 5. Conversation and activity history. 6.
Resolution details and available actions.

Keep conversations readable. Distinguish authors and timestamps. Do not
turn every message into a large floating chat bubble if a simpler
timeline is clearer.

### Asset management

Show relevant fields when they exist in the data model: asset code,
name, category, serial number, condition, operational status, assigned
user, and location.

Keep **asset condition** separate from **asset status**. A device may be
in good physical condition while undergoing maintenance, or be damaged
while still assigned pending return.

Show asset history chronologically. Do not invent purchase dates,
warranty details, or assignment records.

### Dashboard

-   Show only metrics that help users act or understand workload.
-   Use charts only when they answer a real question.
-   Prefer concise summaries and actionable queues over walls of
    statistic cards.
-   Never fabricate metrics or present placeholder values as real.
-   Make time ranges and metric definitions clear.

## 4. Interaction behavior

-   Every visible control must perform a clear, real action.
-   Use specific labels such as "Buat Tiket", "Simpan Perubahan", and
    "Tugaskan Aset".
-   Distinguish primary, secondary, and destructive actions.
-   Explain disabled actions when the reason is not obvious.
-   Show feedback after successful or failed actions.
-   Prevent accidental duplicate submissions.
-   Confirm destructive actions and explain their consequences.
-   Preserve filters and search state during navigation where practical.
-   Do not add animation merely to make the interface feel modern.
-   Keep motion subtle and respect reduced-motion preferences.

## 5. Accessibility and responsive behavior

-   Use semantic HTML and correct heading order.
-   Give every form control a programmatic label.
-   Support keyboard navigation and visible focus states.
-   Maintain sufficient contrast.
-   Do not rely only on color, hover, or icons to communicate meaning.
-   Give icon-only buttons accessible names and tooltips where
    appropriate.
-   Ensure dialogs are keyboard-operable and manage focus correctly.
-   Use comfortable touch targets on mobile.
-   Check desktop, tablet, and mobile widths.
-   Prevent unintended horizontal overflow.

## 6. Avoid these AI-generated patterns

Do not: - Add a giant gradient hero to an ordinary CRUD page. - Use blue
or purple glow as a substitute for hierarchy. - Put every section inside
a rounded card. - Add random decorative icons beside every heading. -
Add arbitrary charts, progress rings, or meaningless statistics. - Use
generic copy such as "Welcome to your modern workspace" when a direct
task label is better. - Repeat the same three-card layout on every
page. - Make every button excessively pill-shaped unless the existing
design system requires it. - Add gradients to buttons, badges, or
backgrounds without a clear brand reason. - Use emoji instead of
interface icons. - Display fake users, ticket counts, activity, or asset
data as real. - Add unnecessary animation, parallax, glassmorphism, or
floating decorations. - Change the entire visual system to make one
screen look impressive.

A simple screen is successful when it is clear, complete, and efficient.

## 7. Implementation workflow

Before changing a UI: 1. Inspect the target page and related pages. 2.
Identify the user's main task and the data needed to complete it. 3.
Inspect existing shared components, styles, tokens, and layout
conventions. 4. Reuse existing components before creating new ones. 5.
Make the smallest coherent change that improves usability. 6. Preserve
business logic, permissions, validation, and data behavior unless
explicitly asked to change them. 7. Check loading, empty, success,
validation, and error states. 8. Check responsive behavior and keyboard
usability. 9. Run the project's formatter, linter, and relevant tests.
10. Summarize changed files and the improvement made.

Do not rewrite unrelated files or refactor the entire frontend for a
localized UI request.

## 8. Technical guardrails

-   Follow the frontend technology and conventions already present in
    the repository.
-   Do not assume React, Inertia, Blade, or another rendering layer
    unless confirmed by the project.
-   Do not introduce a new framework or component library without a
    clear requirement.
-   Avoid dependencies for effects achievable with existing styles and
    components.
-   Keep components focused; abstract only when reuse is real.
-   Preserve API contracts, authorization, and server-side validation.
-   Never rely on frontend-only checks for authorization.
-   Do not expose sensitive data in the interface or client-side code.
-   Use concise, natural Indonesian for the current Indonesian-facing
    interface.

## 9. Definition of done

A UI change is ready when: - The main task is immediately
understandable. - Visual hierarchy works without decorative effects. -
Existing design conventions are respected. - Labels and actions are
specific and understandable. - Data is accurate and placeholders are
clearly identified. - Loading, empty, validation, success, and error
states are considered. - Desktop and mobile layouts work. - Keyboard
focus and accessible labels are present. - No unrelated business logic
or permissions changed. - Formatting, linting, and relevant tests pass
where available.

## Final instruction

Design HelpdeskPro like a dependable internal IT product, not a Dribbble
concept or a generic AI dashboard. Every visual decision must support a
real user task. Prefer clarity and consistency over novelty, and remove
any element that does not earn its place.
