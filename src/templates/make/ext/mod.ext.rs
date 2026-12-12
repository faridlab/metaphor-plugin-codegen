// This directory's extension (hand-written; ADR-0031). The generated mod.rs pulls it in with
// include!, so the lines below resolve against this directory.
//
// Declare the hand-written files of this folder here, with their re-exports, explicitly: a file
// nothing declares is not compiled, and a declaration may carry attributes such as
// #[cfg(feature = "...")].
//
//     pub mod my_hand_written_file;
//     pub use my_hand_written_file::MyType;
