# libsbgn-core 0.1.0

The first Rust release provides SBGN-ML creation, editing and validation for Process Description, Entity Relationship and Activity Flow.

- Use `MapBuilder` to place glyphs by center and connect them by ID. The builder assigns arc IDs, adds process ports and calculates straight arc endpoints.
- Read SBGN-ML 0.1 through 0.3 and write 0.3 using an owned document model with nested glyphs, groups, control points, notes and extension data.
- Check structure, language, geometry and references with `validate`. Run the libSBGN basic phase separately with `validate_schematron`. The [reference map audit](https://matthiaskoenig.github.io/libsbgnpy/schematron-triage/) explains the differences between the rules and current language specifications.
- Try the shared Rust engine in the [interactive scratchpad](https://matthiaskoenig.github.io/libsbgnpy/#try-libsbgnpy). JavaScript and Python bindings use the same authoring operations.

Install with `cargo add libsbgn-core@0.1.0`. See the [Rust API](https://docs.rs/libsbgn-core/0.1.0/libsbgn_core/) for a complete example.

This release covers the core crate. The existing Python distribution has its own version and release cycle. Render extension data is supported. Image rendering is outside the core.
