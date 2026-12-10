# Registry API audit and implementation plan

The registry covers all 64 implemented shadcn UI families across React Aria, Base UI and Radix. Leptos also ships three compositions: Data Table, Date Picker and Typography. Of those **67 families, 53 have at least one identified difference** in public API, interaction or recipe. A family with one missing option counts the same as a family missing keyboard navigation. This is an inventory, not a compatibility score.

Start with keyboard access, native form submission and search. Then expose the state and parts that apps need to build richer controls. Keep existing builders working: a part that is already generated internally only needs a separate API when callers need to replace, position, configure or observe it.

## What the audit measured

The audit compared the [shipped Leptos templates](https://github.com/nickwelsh/shadcn-leptos/tree/bcf12619e6cbf519a63e4adccd2c12db04884b25/registry/templates) with [upstream React Aria, Base UI and Radix](https://github.com/shadcn-ui/ui/tree/c666d3cf934de461faf5ebfb24717cf06ab3bbd5/apps/v4/registry/bases). The upstream UI implementation files matched the [CI pin](https://github.com/shadcn-ui/ui/tree/c1ead5c92572ce6e95dc7bb3221feaf2b3aa59a7/apps/v4/registry/bases). The review covered 404 distinct family/export pairs, including hooks and types. The three compositions were compared with upstream examples, not counted as missing registry exports. The upstream `form` entry contains no implementation.

Most findings below come from source, including the primitives to which the wrappers delegate. Two differences were also reproduced in Chromium on the same Nova fixture:

| Probe | React Aria reference | Leptos |
| --- | --- | --- |
| Orders table: Tab, ArrowRight, ArrowDown | Focus enters the “Tea / 3” row, then moves to the “Tea” cell and the “Total” cell. | Focus stays on the document body for all three keys. |
| Command palette: search `Open`, then `Opén` | Both queries find “Open file.” | `Open` finds it; `Opén` yields “No results found.” |

The [passing 512-case run](https://github.com/nickwelsh/shadcn-leptos/actions/runs/48627653694) verifies the states in those fixtures. It does not establish full behavior, accessibility or prop parity. The goal below is equivalent behavior through public Rust APIs, not identical React names or support for every third-party plugin. Use the source for the named base when behaviors differ; preserve the existing default and expose an option when both behaviors matter.

## Phase 1: Make everyday keyboard, search and form interactions work

| Family | Current behavior → work to close the gap |
| --- | --- |
| `table` | Native table parts render, but lack Aria grid navigation, row selection and sort requests. Support these on the table itself; Data Table's internal sort is not a substitute. |
| `checkbox`, `switch` | Checked state and change callbacks work. Forward name, submitted value and required state to the actual input, not its enclosing label. |
| `command` | Flat substring search and keyboard selection work. Match the reference's locale-aware default and expose a custom filter. Finish entry composition in phase 3. |
| `button`, `item` | A link-styled button remains a button; an item remains a div. Provide actual navigable anchors with the same styling, preserving button semantics for actions. |

**Exit checks:** Reproduce both probes above, including an unrelated search that must return no results. Check checked/unchecked `FormData`, disabled-field omission and required validity through a native form. Tab to a link-styled anchor and follow it with Enter. Select a table row and request a sort through the public API; verify both the event and the resulting accessible state.

## Phase 2: Let applications own control state

| Family | Current behavior → work to close the gap |
| --- | --- |
| `accordion` | Initial expansion works. Expose controlled keys/change events, group disable, non-collapsible single mode and inter-trigger arrow/Home/End navigation. |
| `collapsible`, `trace` | Initial open state works. Allow the parent to accept or reject expansion changes. For Collapsible, expose trigger/panel composition and the choice to keep or unmount hidden content. |
| `tabs` | Orientation and disabled tabs work. Add controlled selection/change, manual activation, rich triggers, independently placed parts and optional keep-mounted panels. |
| `radio-group` | Named radios work. Add horizontal orientation, required/read-only and a focus-loop option. Propagate changes to group disabled state to the actual inputs after mount. |
| `slider` | One or more thumbs and live values work. Expose named thumb inputs, an end-of-interaction callback, minimum thumb separation and inverted direction. |
| `toggle`, `toggle-group` | Pressed state and arrow movement exist. Forward typed press events/button type on Toggle; expose wrapping and roving-focus choices on the group. |
| `direction`, `label` | DOM direction and native label association exist. Expose scoped locale/direction to consumers and contextual label association without breaking explicit `for` or nesting. |

**Exit checks:** Have a parent reject a change and later set it programmatically. Focus a manual tab without selecting it; preserve typed panel content only in keep-mounted mode. Disable an already mounted radio group and attempt input. Drag a range thumb through its neighbor; verify separation, submitted values and one commit notification. Nest opposite directions and verify consumers read the nearest scope.

## Phase 3: Support real collections, dates and questionnaires

Build on phase 2's state conventions. Keep today's flat-list and single-date builders as shortcuts for the common cases.

| Family | Current behavior → work to close the gap |
| --- | --- |
| `select` | Single selection and type-ahead work. Add searchable/multiple selection, groups, labels, separators, replaceable trigger/value/list/empty content, positioning and Base/Radix scroll controls. |
| `combobox` | Multiple selection and chip removal already work. Add grouped/rich/individually disabled items, replaceable chips and empty views, single-select clear, controlled query/open, custom filtering and popup anchor/placement. |
| `command` | After the phase 1 search fix, add groups, separators, shortcuts, rich/disabled entries and a palette dialog with its own accessible heading and description. |
| `calendar` | One date and two-click range work. Add controlled selection/focus, disjoint dates, multiple months, month/year dropdowns, customizable day cells/outside days and equivalent configuration for range mode. |
| `date-picker` | A single internally owned date displays as ISO text. Use the Calendar work to support editable/localized dates, controlled month, multi-month range and date-of-birth recipes. Natural-language parsing is application code. |
| `input-otp` | Length, active cells and one split work. Expose arbitrary groups, slots and separators, input pattern, paste transformation and completion notification. |
| `questionnaire` | The generated wizard validates and navigates. Add controlled current item and per-item changes, rich/disabled choices, custom actions/errors, letter/number shortcuts and Ctrl/Cmd+Enter confirmation. |

**Exit checks:** Filter a grouped list, skip a disabled result with the keyboard, select two items and remove one chip. Clear a single selection. Select a range spanning two visible months with an unavailable date; compare selection and focus to upstream. Paste a formatted OTP into three groups. Complete a questionnaire without a pointer and assert submitted answers, not just the displayed step.

## Phase 4: Compose overlays and coordinate navigation

Start with popup placement and portal targets, then apply those capabilities to menus and navigation. Coordinate phase 3 popup work here rather than adding a second positioning API.

| Family | Current behavior → work to close the gap |
| --- | --- |
| `popover`, `hover-card`, `tooltip` | Content already opens and dismisses. Expose side/alignment, offsets and replaceable anchors/triggers where applicable. Hover Card and Tooltip need controlled open and delays; Tooltip also needs rich content and shared timing. |
| `dialog`, `alert-dialog`, `sheet` | Modal content and backdrops already exist. Expose overlay/portal composition for Dialog and Alert Dialog, associate Dialog's title automatically, and let an Alert Dialog action stay open for the Base behavior. Preserve Sheet through its exit transition before closing. |
| `drawer` | Directional swipe and handle exist. Add snap points, non-modal mode, independently composable overlay/content and coordinated nested drawers. |
| `context-menu`, `dropdown-menu` | Checked/radio items and submenus exist. Expose portal target and placement/offsets; let Dropdown Menu replace its trigger and drive root open state. Search a buffered prefix of visible labels rather than one character of internal keys. |
| `menubar`, `navigation-menu` | Keyboard switching in Menubar and individual navigation disclosures work. Add Menubar hover switching while open, groups/radio groups, alignment and portal control. Coordinate active navigation items, direction keys, positioner and shared viewport. |
| `sidebar` | Desktop collapse, mobile sheet and Ctrl/Cmd+B exist. Expose mobile state/toggle, write the open-state cookie, and support collapsed-item tooltips, hover-only actions and configurable skeleton content. |
| `toast`, `sonner` | Timed notices, keyboard focus and stack expansion exist. Add actions, swipe dismissal and an injectable manager with composable Toast parts/status icons; pause Toast expiry during hover/focus. Add Sonner placement, action/cancel, status and promise transitions. |

**Exit checks:** Position a popup at both viewport edges and inside a modal; Escape closes only the top layer and returns focus to the correct trigger. Switch sibling menus by pointer and keyboard. Snap and dismiss a nested drawer without closing its parent. Observe a sidebar cookie write and a separate mobile toggle. Hold focus on a timed Toast beyond its expiry, then leave; verify it expires after resuming. Resolve and reject a promise notice without creating duplicate notices.

## Phase 5: Finish data, layout and presentation recipes

Use the table selection contract from phase 1 for Data Table. The other groups below can land independently.

| Family | Current behavior → work to close the gap |
| --- | --- |
| `data-table`, `chart` | Data Table sorts, filters and pages string rows. Add row selection, column visibility and custom cells/actions from the payments example. Chart draws four single-series chart kinds; add multi-series configuration, container/style composition, interactive tooltips and custom legend content. |
| `carousel`, `resizable` | Dragging slides and resizing two panels work. Expose Carousel slide control/subscription, looping, extension points and composable parts. Support arbitrary panels, min/max constraints, collapse and resize/layout-change callbacks. |
| `message-scroller`, `scroll-area` | Autoscroll and native scrolling work. Expose the message scroll controller, visibility/scrollability subscriptions and independently placed viewport/content/button. Expose a configurable Base/Radix-style scrollbar on Scroll Area. |
| `attachment`, `badge`, `bubble`, `button-group`, `marker` | Styled parts exist but choose fixed elements. Let callers replace the Attachment trigger, Badge, Bubble parts, Button Group text and Marker root without extra wrappers; expose Attachment action variant/size. |
| `avatar`, `breadcrumb`, `separator` | Fallback, page/separator helpers and semantic separators exist. Add delayed avatar fallback, automatic current-page/separator handling for breadcrumb collections and decorative separator mode. |
| `code-block`, `progress`, `typography` | Copy, progress display and text recipes exist. Add wrapping, numbering, start line and automatic line splitting; composable progress parts and value renderer; and the upstream Typography Table recipe. |

**Exit checks:** Hide a column and invoke a custom action on a selected row. Hover two chart series and verify values and legend labels. Drive a looping carousel externally and observe its selection; resize and collapse the middle of three constrained panels. Run the upstream presentation examples with a non-default root, line number or value renderer and compare the resulting semantics and pixels.

## When to mark a gap closed

For each row, exercise the capability through a fresh CLI install. Keep a paired regression case in [the parity suite](../tests/parity) that distinguishes the new behavior from the old one. Assert observable outcomes such as focus, form values and callbacks; use exact pixel comparisons for visible states. Keep individual installs and all eight styles green in Chromium, Firefox and WebKit, with the existing parallel workflow. Native Safari and mobile device runs are outside this plan.

If a capability is already possible, record the public Rust example and its passing case instead of adding another builder. If the project chooses a deliberate difference, document the affected upstream base, the Rust alternative and the reason; don't count that as implemented. On upstream pin updates, recheck registry membership and changed public exports against this inventory before carrying the findings forward.

**No specific gap identified in this audit (14):** `alert`, `aspect-ratio`, `card`, `empty`, `field`, `input`, `input-group`, `kbd`, `message`, `native-select`, `pagination`, `skeleton`, `spinner`, `textarea`. Keep their current coverage; this finding is not a claim about every possible composition or assistive technology.
