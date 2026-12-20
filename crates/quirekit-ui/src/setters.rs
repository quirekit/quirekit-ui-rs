/// Builder methods that store one value. `flag` sets a boolean, `maybe` and `some` fill an option.
#[doc(hidden)]
#[macro_export]
macro_rules! setters {
    ($($(#[$doc:meta])* $kind:ident $name:ident $(: $ty:ty)?;)*) => {
        $($crate::setters!(@one $(#[$doc])* $kind $name $(: $ty)?);)*
    };
    (@one $(#[$doc:meta])* flag $name:ident) => {
        $(#[$doc])*
        pub fn $name(mut self) -> Self {
            self.$name = true;
            self
        }
    };
    (@one $(#[$doc:meta])* value $name:ident : $ty:ty) => {
        $(#[$doc])*
        pub fn $name(mut self, $name: $ty) -> Self {
            self.$name = $name;
            self
        }
    };
    (@one $(#[$doc:meta])* maybe $name:ident : $ty:ty) => {
        $(#[$doc])*
        pub fn $name(mut self, $name: impl Into<$ty>) -> Self {
            self.$name = Some($name.into());
            self
        }
    };
    (@one $(#[$doc:meta])* some $name:ident : $ty:ty) => {
        $(#[$doc])*
        pub fn $name(mut self, $name: $ty) -> Self {
            self.$name = Some($name);
            self
        }
    };
}
