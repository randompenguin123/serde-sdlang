#![expect(unused_imports, unused_macros, reason = "False positives")]

#[macro_pub::macro_pub(crate)]
macro_rules! ensure {
    ($boolean:expr) => {
        if !$boolean {
            return true;
        }
    };
}

#[macro_pub::macro_pub(crate)]
macro_rules! assert {
    ($boolean:expr) => {
        if !$boolean {
            return false;
        }
    };
}

#[macro_pub::macro_pub(crate)]
macro_rules! test {
    { [$module:ident] $($name:ident($($argument:tt)*) { $($body:tt)* })* } => {
        #[cfg(test)]
        mod $module {
            use super::*;

            $(
                #[quickcheck_macros::quickcheck]
                fn $name($($argument)*) -> bool {
                    $($body)*
                    true
                }
            )*
        }
    };
}
