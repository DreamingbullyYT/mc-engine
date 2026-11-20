# Collision-shape fixtures

## Format

Fixture v1 is a plain-text, reviewable format. Each data row is:

`name|box_count|boxes`

Boxes are semicolon-separated; each box is six comma-separated numbers:
`min_x,min_y,min_z,max_x,max_y,max_z`. Coordinates are block-local.

## Provenance status

`geometry_sanity_v1.txt` is **engine-authored synthetic geometry**, not captured Minecraft data. It covers empty, full cube, bottom slab, and a two-box stair-like composition to exercise fixture parsing and local bounds. Tests check row structure, shape count, and the expected coordinate strings.

These fixtures are not parity tests and must not be used to claim vanilla collision behavior. When real reference observations are captured, use a separate fixture set with each row's block/state identifier, game version, observation method, and source evidence documented. Keep synthetic fixtures clearly labeled and separate.

## Future parity fixtures

Record the complete block state string (not only numeric state ID), target version (26.3), shape category, boxes, and observation provenance. For multi-box shapes preserve box ordering only if the reference API exposes a meaningful order; otherwise compare canonicalized box sets. Validate numeric precision and use exact comparisons for integer/half-block coordinates unless reference evidence shows floating-point variation.
