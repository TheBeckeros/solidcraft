//! Opt-in per-part histories, with each cursor saved by feature ID. The saved model
//! opens at the assembly end. Older files use global history, and older readers can
//! open the complete assembly while preserving the unrecognised history setting.
