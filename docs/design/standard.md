# Design standard

The rules the UI reviewer judges screens and mockups against. A rule that doesn't fit this project
is crossed out here with a reason, not silently ignored.

**In CrabShare:** the theme is the custom properties in `:root` of `static/style.css` (colours, with
a dark variant). There is no spacing, type or motion scale yet, so rules 6, 7 and 14 ask for the
same few values reused until one exists.

## The idea comes first

Before a mockup is drawn, write two lines at the top of it:

- **The idea:** one sentence on what makes this product's screen different from any other app's.
- **The signature move:** the one interaction someone would describe to a friend.

Then the screens must carry both.

1. **One signature move.** Each screen or flow has one interaction specific to this product, named
   before the design starts. Fade-in on scroll, hover lifts and spinners are polish, not a
   signature move.
2. **Not a default look.** Generated designs tend to land in one of four looks. If a screen shares
   three or more features with one of them, go back to the idea:
   - *Paper edition:* serif headline with one italic word in the accent colour, small mono labels
     everywhere, city names in a corner.
   - *Launch page:* black background, purple glow, a tilted product screenshot.
   - *Dashboard:* a row of four stat cards with sparklines above a table.
   - *Dark dev tool:* near-black panels, mono type, thin borders, a command bar.

   The look itself is not banned. A trading screen can be dense and dark. It has to be chosen for
   the idea, and it still needs the signature move.
3. **The swap test.** Imagine a competitor's name and logo on the screen. If nothing feels off, the
   idea never reached the page.

Watch for the overcorrection: told to avoid generic, a model drifts to the studio portfolio look
(off-white, giant headline, numbered mono labels, a clock in the header). Aim for specific, not for
minimal.

## Craft

4. **One primary action per screen.** It is the most prominent control. Everything else is quieter.
5. **Clear hierarchy.** In two seconds a reader can tell what the screen is for, what the main
   content is, and what to do next.
6. **Spacing comes from the scale.** Related things sit close, unrelated things sit apart. No two
   near-identical gaps (12px next to 14px).
7. **Type comes from the scale.** At most three sizes and two weights on one screen. Body text is
   comfortable to read (lines of roughly 45 to 80 characters).
8. **Colour comes from the theme.** One accent, for actions and emphasis only. Each status colour
   means one thing.
9. **Consistent shapes.** One radius family, one border weight, one shadow style. Nested corners
   match their container.
10. **Alignment.** Elements share edges and baselines. Nothing sits a few pixels off a grid line.
11. **Every state is designed.** Empty, loading, error, long content, one item and many. An empty
    state says what to do next.
12. **Density fits the job.** Data-heavy screens are compact and scannable; onboarding breathes.
    Not the same padding everywhere.
13. **Works at phone and desktop widths.** No horizontal scroll, no clipped text, tap targets big
    enough to hit.
14. **Motion has a purpose.** It shows where something came from or confirms an action. Short (about
    150 to 250 ms), from the motion tokens, and off when the user prefers reduced motion.
15. **Copy is plain and specific.** Buttons say what they do. Errors say what happened and how to
    fix it.
16. **No leftover scaffolding.** No placeholder text, default framework styling, or unstyled native
    controls next to styled ones.

## Learned in this project

Rules added from the owner's picks and rejections, each with the date and the reason.

- <date: rule, and the mockup or screen that taught it>

## Sources

- Rules 1 to 3 and the overcorrection note: adapted from Tobia Donadon's write-up of the Construct
  Design guide (four default looks, signature move, swap test).
- Rules 4 to 16: the harness's UI research brief, 2026-12-04.
