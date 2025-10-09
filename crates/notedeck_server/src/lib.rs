pub mod handlers;
pub mod models;
pub mod server;

pub use server::start_server;

// Test that the server integration compiles correctly
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_server_integration() {
        // This test just verifies that the notedeck_server crate can be imported
        // and the start_server function is available
        assert!(true); // Placeholder test
    }
}
