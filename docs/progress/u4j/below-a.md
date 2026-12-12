# U4j remaining visual checks

The lead opened `compare-symbol.png`, `compare-footprint.png` and
`compare-footprint-blend.png` from `$TMP/u3-afcbe6f4b/merged` on seat-app2.
The comparison fills the Checks dock. At 1440 by 900 the preview, verdict,
tabs and slider fit together.

- The symbol in this fixture matches the library. Where symbols differ, the
  two drawings retain KiCad's shared colour. The Summary lists differences.
- The configured libraries lack the fixture footprint. The verdict explains
  that absence. The slider shows 50% and 25% in the two scenes. These pictures
  cannot show how two overlapping footprints look with the red and accent tints.
- UI-b2-93 requires both footprints to fade at the midpoint. At 0 and 100
  the slider retains KiCad's opacity values.
- Small and dark variants still need grading.
