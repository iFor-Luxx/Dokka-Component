//! Estados de la casilla.

/// Cómo está una casilla.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CheckState {
    #[default]
    Off,
    On,
    /// Gobierna varias y solo algunas están marcadas: lleva un guion.
    Mixed,
}

impl From<bool> for CheckState {
    fn from(checked: bool) -> Self {
        if checked { Self::On } else { Self::Off }
    }
}

/// Estado de la casilla principal según las que dependen de ella.
pub fn check_group_state(children: &[bool]) -> CheckState {
    let marked = children.iter().filter(|&&child| child).count();
    match marked {
        0 => CheckState::Off,
        all if all == children.len() => CheckState::On,
        _ => CheckState::Mixed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parent_shows_a_dash_when_only_some_are_marked() {
        assert_eq!(check_group_state(&[false, false]), CheckState::Off);
        assert_eq!(check_group_state(&[true, false]), CheckState::Mixed);
        assert_eq!(check_group_state(&[true, true]), CheckState::On);
        assert_eq!(check_group_state(&[]), CheckState::Off);
    }
}
