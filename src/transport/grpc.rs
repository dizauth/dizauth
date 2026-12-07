//! gRPC transport boundary.
//!
//! This is intentionally a placeholder until the first public API has a
//! versioned protobuf contract. Add generated `tonic` bindings here, not to
//! the domain layer, so REST and gRPC remain interchangeable adapters.

/// Marks the module that will own the gRPC server implementation.
#[derive(Debug, Default)]
pub struct GrpcTransport;
