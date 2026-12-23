# Engine-owned values

`engine_core` owns the values shared across project files and provider boundaries.

## Persistent identity

`ProjectId`, `EntityId`, `AssetId`, `PrefabId`, `ComponentTypeId` and `BehaviorId` are distinct Rust types. Generate an ID once with `generate()` and preserve it when saving or loading. Human-readable serialization uses hyphenated UUID strings. `from_u128()` and `FromStr` support deterministic fixtures and imported identities.

`RuntimeHandle<T>` is transient and has no serialization implementation. A `HandlePool<T>` validates both the originating pool and slot generation. Releasing a handle invalidates all copies. Exhausted generations are retired. Providers keep their associated values separately.

## Math and units

The coordinate system is right-handed and Y-up, with negative Z as forward. `Transform` maps local coordinates to the parent using translation in meters, rotation in `(x, y, z, w)` quaternion order and dimensionless scale. Rotations should be unit quaternions. `Radians`, `Meters` and `Seconds` identify common scalar units. `Bounds` is a finite, ordered axis-aligned box and validates its values on construction and deserialization.

Vector and transform fields use `f32`. General vector and transform values permit arbitrary floats in memory. Project validation must reject non-finite values and invalid rotations before runtime use.

## Provider metadata

`ProviderDescriptor` records the provider ID, release version, supported contract range, category, required host services, capabilities, portability notes, unsupported features and diagnostic counter names. Version ranges include the minimum and exclude the maximum. `Version` represents major, minor and patch release components and serializes as a string such as `1.2.3`. Prerelease and build metadata are not represented.

Portable features use `ProviderCapability` names serialized in snake case. Provider-specific features use explicitly non-portable names such as `provider.jolt.vehicle_controller`. Provider IDs and extension names are validated during parsing and deserialization.
