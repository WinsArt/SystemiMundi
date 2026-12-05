# Model files (`stock_flow`): assumptions

*German translation: [../de/annahmen/bestand_fluss.md](../de/annahmen/bestand_fluss.md)*

The module itself has one fixed number: the time step `dt` = 1 year (the engine steps by years).

Every number of a model is a constant in its scenario file, with unit, range and source, and is
listed with the other assumptions as `<model>.<constant>` (`<model>.<constant>.<region>` for values
per region). The ranges are for sliders and sensitivity analysis; unlike some Rust modules, a model
file does not refuse a value outside its range.

The population model as a file (`scenarios/population_file_model.toml`) has the same three
assumptions as the Rust module: [population.md](population.md).
