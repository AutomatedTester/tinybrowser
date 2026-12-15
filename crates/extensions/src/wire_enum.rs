macro_rules! wire_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident $(all = $count:literal)? $(skip_parse = $skip:ident)? {
            $($variant:ident => $wire:literal),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        $vis enum $name {
            $(
                #[serde(rename = $wire)]
                $variant,
            )+
        }

        wire_enum!(@impl $name $(all = $count)? $(skip_parse = $skip)? {
            $($variant => $wire),+
        });
    };
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident $(all = $count:literal)? $(skip_parse = $skip:ident)? preserve_serde_names {
            $($variant:ident => $wire:literal),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        $vis enum $name {
            $($variant),+
        }

        wire_enum!(@impl $name $(all = $count)? $(skip_parse = $skip)? {
            $($variant => $wire),+
        });
    };
    (
        @impl $name:ident $(all = $count:literal)? $(skip_parse = $skip:ident)? {
            $($variant:ident => $wire:literal),+
        }
    ) => {
        impl $name {
            wire_enum!(@all $(all = $count)? { $($variant),+ });

            #[must_use]
            pub fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $wire),+
                }
            }

            #[must_use]
            pub fn parse(value: &str) -> Option<Self> {
                let parsed = match value {
                    $($wire => Self::$variant,)+
                    _ => return None,
                };
                $(if matches!(parsed, Self::$skip) {
                    return None;
                })?
                Some(parsed)
            }
        }
    };
    (@all all = $count:literal { $($variant:ident),+ }) => {
        pub const ALL: [Self; $count] = [$(Self::$variant),+];
    };
    (@all { $($variant:ident),+ }) => {};
}
