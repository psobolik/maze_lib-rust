//! A library for generating and working with mazes.

/// A module for generating mazes.
pub mod maze_generator;

/// A module that models a maze and its constituent parts.
pub mod maze;

pub use maze::cell::Cell;
pub use maze::cell_edge::CellEdge;
pub use maze::coordinates::Coordinates;
pub use maze::direction::Direction;
pub use maze::Maze;
