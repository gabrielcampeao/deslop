# 5. UI slop and the generated landing page

Ask a model for a landing page with no direction and the result is predictable enough to draw from memory. That predictability is the slop. A page that could belong to any product says nothing about this one.

![Generated landing page anatomy](../assets/landing_anatomy.svg)

## The catalog

| Tell | What you see | Why models do it | Fix |
| --- | --- | --- | --- |
| Purple and indigo | `bg-indigo-500` buttons, violet to fuchsia gradients | Tailwind demos and starters used indigo for years; the most copied example wins | One brand color picked for this product, used sparingly |
| Gradients everywhere | Hero background, gradient text with `bg-clip-text`, gradient borders | Cheap way to look designed | Flat fills. A gradient only when it carries meaning, such as a heat scale |
| Glow | Blurred colored blobs behind the hero, neon text shadow, glowing buttons | "Futuristic" signal from countless AI product sites | Contrast and type weight for emphasis |
| Shadow stacks | `shadow-xl` on every card, inner shadow inside a bordered box inside a shadowed box | Each component generated in isolation gets its own depth | One elevation level, or borders, not both |
| Border inside border | Card in a card in a panel, each with a border and radius | No global layout plan | Remove a layer. Use spacing and alignment to group |
| Glassmorphism | `backdrop-blur` with `bg-white/10` | Trend in the training data | Solid surfaces with enough contrast |
| Same radius on everything | `rounded-2xl` on buttons, cards, inputs, images | Default tokens | One small radius, applied on purpose |
| Stock typeface | Inter, Roboto, Poppins, Arial, the system stack | Safest token in the distribution | A typeface with character, paired deliberately with a mono or serif |
| Centered everything | Every section `text-center` with `mx-auto max-w-2xl` | Safe symmetry | Left aligned text on a grid. Center only the hero, if at all |
| Too much empty space | `py-32` sections with one sentence each | Mimics premium sites without their content | Density that matches the content. Whitespace should group, not pad |
| Identical icon grid | Three or six feature cards, each with a stock line icon in a tinted circle | Template memory | Fewer features, shown with real screenshots or data |
| The fake dashboard | A screenshot mockup of charts that are not the product | Signals "SaaS" | Show the actual product or nothing |
| The same search bar | Rounded pill input with a magnifier on the left and `⌘K` on the right | Copied pattern | Only if search is a real feature, styled with the rest |
| Hover theater | `hover:scale-105`, `hover:-translate-y-1`, `transition-all` on everything | Motion as decoration | Motion only for state changes |
| Pulse and bounce | `animate-pulse` badges, bouncing arrows | Attention grabbing default | Remove |
| Emoji as icons | Rockets, sparkles and check marks in headings and lists | Cheap visual anchors | Real icons or none |
| Generic copy | `Supercharge your workflow`, `Unlock the power of`, `Seamless`, `Trusted by thousands` | Marketing average | Specific claim with a number: who, what, how much faster |
| Social proof template | Row of grey logos, three testimonials with avatar circles and five stars | Template | Real customers with names and links, or skip it |
| Pricing template | Three tiers, the middle one "Most popular" with a gradient border | Template | Pricing that matches the business |

## Why it happens, in one paragraph

Each section of the page is generated as the most likely section for "SaaS landing page", with the most likely component library classes. No step asks "what is true about this product that is not true about others". Anthropic's guidance on frontend aesthetics names the result directly: unguided output converges on Inter, purple gradients on white and minimal animation, and explicit steering away from those defaults improves results immediately.

## How to brief a model so it does not happen

1. **Give a direction, not a genre.** "Editorial, black on off white, one red accent, serif headlines, dense tables" beats "modern and clean".
2. **Name what to avoid.** No purple, no gradients, no glow, no glassmorphism, no emoji, no Inter, no centered sections after the hero, no nested cards.
3. **Give real content first.** Product name, the one number that matters, real screenshots. Layout follows content, not the reverse.
4. **Fix the tokens.** One typeface pair, one accent, one radius, one shadow or none, a spacing scale. Put them in a design file the model must read.
5. **Review against a checklist** (below), then run `deslop check` on the markup and styles.

## Checklist

* Could this page belong to a competitor with only the name swapped? Then it is slop.
* Count the colors. More than one accent needs a reason.
* Count the shadows and borders on one card. More than one needs a reason.
* Is any text centered outside the hero?
* Is there any gradient, glow, blur or emoji? Remove it unless it carries information.
* Does every claim have a number or a proper noun?

## Inside the product: dashboards and app screens

The same defaults leak into the screens people use every day, where they cost more than looks. A generated CRM or admin panel tends to open on a dashboard of floating cards: a large greeting with the user's name and an emoji, a motivational tagline, a team member count, a chart with no legend, a card of "AI insights", and a pulsing "All systems operational" badge. The work the user came to do sits at the bottom, inside yet another card.

| Tell | What you see | Fix |
| --- | --- | --- |
| Greeting header | `Welcome back, Ana` with an emoji and a subtitle | Open on the task list: what is overdue, what failed, what needs a decision |
| Vanity metrics on the home screen | Team size, win rate, active deals in big number cards | Keep the dashboard, move it one click away. The home screen shows actions |
| Rare action in prime space | A bright "Invite team" button on every page | Put it where the team is managed |
| Hover without a click | Cards that lift and cast a shadow but do nothing when clicked | Hover only on things that respond. Make the whole row the target |
| Slow decorative motion | Long transitions on static content | Short, or none |
| Status filler | `All systems operational`, a pulsing dot, a tagline under every heading | Delete. The user knows what a recent deal is |
| Redundant form help | Label "First name", placeholder "Enter your first name", help text repeating it again | Say it once |
| Unsafe defaults | Invite form preselects the admin role | Default to the least destructive option. Promote later, on a separate screen |
| Kanban by reflex | Every list rendered as a board of cards | A table with filters and CSV export is often what the user needs |
| Overcorrection | Cream background and serif type everywhere to look "not AI" | Another default. Choose from the brief, not against the stereotype |

None of these is a bug. The screen works. The cost is that it looks like every other generated product, buries the urgent work, and tells the client nobody paid attention.

## Write the brief before the prompt

The common cause is missing intent. With no decisions in the prompt, the model fills every gap with the average of its training data. Write these down first, even if the model helps you draft them:

1. **Who uses it.** One persona: a salesperson, an engineer, someone in HR. What they do every day on this screen.
2. **Hierarchy.** The frequent and urgent actions first. Rare actions one level down.
3. **Scope.** What the screen has, and what it deliberately does not have.
4. **Business rules.** What must be prevented. Which defaults protect the user from a costly mistake.
5. **Realistic data.** Long names, values in the millions, empty states, small screens. A card that only looks good with "John" and "$1,200" is not done.
6. **References.** Products in the same domain whose information architecture you trust. Copy their order of operations, not their look.

"Modern" is not a direction. Ask the model to interview you until the brief is complete, then hand it the brief and the avoid list. After generation, ask it to list what makes the result look generated, then fix those items.

## What deslop does here

`src/ui.rs` scans HTML, CSS, JSX, TSX, Vue and Svelte files for the mechanical tells: glow, shadows, gradients, glass, motion, oversized radius, purple family classes and hex colors, stock fonts, emoji, generic copy, app shell filler such as greetings and status lines, too many centered blocks, oversized gaps, too many stock icons, bordered or shadowed boxes nested inside each other, and role pickers whose default is a privileged choice such as admin or owner. See [examples/landing_slop.html](../../examples/landing_slop.html) and its report.
