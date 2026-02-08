pub mod connection;
pub mod handler;
pub mod messages;
pub mod state;

// Module de tests, compilé uniquement avec `cargo test`
#[cfg(test)]
mod tests_mock_socket;
#[cfg(test)]
mod tests_mock_general;
#[cfg(test)]
mod messages_tests;