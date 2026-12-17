//! The second puzzle starts in the second main phase. Only the resources
//! relevant to this position are tracked. Unused lands stay untapped.
use std::fmt::Write;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Main,
    Leaving,
    Hand,
    Discard,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct State {
    white: u8,
    blue: u8,
    wealth: u8,
    stability: u8,
    diplomacy: u8,
    policy_in_play: bool,
    reorganized: bool,
    influence: u8,
    phase: Phase,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Action {
    Diplomacy,
    Policy,
    Reform,
    End,
    Rescue,
    Decline,
}
use Action::*;

impl Action {
    fn name(self) -> &'static str {
        match self {
            Diplomacy => "侨界联络",
            Policy => "临时约法",
            Reform => "改组",
            End => "结束回合",
            Rescue => "支付 2 点回手",
            Decline => "放弃回手",
        }
    }
}

impl State {
    const START: Self = Self {
        white: 2,
        blue: 2,
        wealth: 0,
        stability: 10,
        diplomacy: 2,
        policy_in_play: false,
        reorganized: false,
        influence: 6,
        phase: Phase::Main,
    };

    fn available(self) -> u8 {
        self.white + self.blue + self.wealth
    }

    fn pay(&mut self, amount: u8) {
        // Pay a printed colour before generic costs. Spend wealth before
        // tapping another land so a later spell can use its colour.
        let from_wealth = self.wealth.min(amount);
        self.wealth -= from_wealth;
        let from_blue = self.blue.min(amount - from_wealth);
        self.blue -= from_blue;
        self.white -= amount - from_wealth - from_blue;
    }

    fn play(mut self, action: Action) -> Option<Self> {
        match (self.phase, action) {
            (Phase::Main, Diplomacy) if self.diplomacy > 0 && self.blue + self.wealth > 0 => {
                if self.blue > 0 {
                    self.blue -= 1;
                } else {
                    self.wealth -= 1;
                }
                if self.diplomacy == 2 {
                    self.wealth += 2;
                }
                self.diplomacy -= 1;
                self.stability += 1;
            }
            (Phase::Main, Policy)
                if !self.policy_in_play
                    && self.available() >= 2
                    && self.white + self.wealth > 0 =>
            {
                if self.white > 0 {
                    self.white -= 1;
                } else {
                    self.wealth -= 1;
                }
                self.pay(1);
                self.policy_in_play = true;
                self.influence = (self.influence + 1).min(8);
            }
            (Phase::Main, Reform) if self.policy_in_play && !self.reorganized => {
                self.policy_in_play = false;
                self.reorganized = true;
                self.wealth += 1;
            }
            // The opponent's only action is Political Assassination.
            (Phase::Main, End) => self.phase = Phase::Leaving,
            (Phase::Leaving, Rescue) if self.available() >= 2 => {
                self.pay(2);
                self.phase = Phase::Hand;
            }
            (Phase::Leaving, Decline) => self.phase = Phase::Discard,
            _ => return None,
        }
        Some(self)
    }
}

// Store each reachable position once, including all legal actions from it.
pub fn positions() -> String {
    let mut states = vec![State::START];
    let mut data = String::new();
    let mut i = 0;
    while i < states.len() {
        let s = states[i];
        let status = match s.phase {
            Phase::Main => "在场",
            Phase::Leaving => "离场",
            Phase::Hand => "回到手牌",
            Phase::Discard => "进入弃牌堆",
        };
        let heading = match s.phase {
            Phase::Main => "第二主阶段",
            Phase::Leaving => "对手施放《政治暗杀》",
            _ if s.influence == 8 => "革命派执政",
            _ => "未达执政门槛",
        };
        write!(data,"{{white:{},blue:{},wealth:{},stability:{},influence:{},diplomacy:{},policy:{},reformed:{},status:{status:?},heading:{heading:?},moves:[",
            s.white,s.blue,s.wealth,s.stability,s.influence,s.diplomacy,s.policy_in_play,s.reorganized).unwrap();
        for action in [Diplomacy, Policy, Reform, End, Rescue, Decline] {
            if let Some(next) = s.play(action) {
                let dest = states.iter().position(|&v| v == next).unwrap_or_else(|| {
                    states.push(next);
                    states.len() - 1
                });
                write!(data, "[{:?},{dest}],", action.name()).unwrap();
            }
        }
        data.push_str("]},\n");
        i += 1;
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replaying_policy_can_win_and_save_sun() {
        let mut s = State::START;
        for action in [Diplomacy, Policy, Reform, Policy, End, Rescue] {
            s = s.play(action).unwrap();
        }
        assert_eq!(s.influence, 8);
        assert_eq!(s.phase, Phase::Hand);
        assert_eq!(s.available(), 0);
    }

    #[test]
    fn only_first_diplomacy_funds_the_return() {
        let mut s = State::START;
        for action in [Diplomacy, Diplomacy, Policy, Reform, Policy, End] {
            s = s.play(action).unwrap();
        }
        assert_eq!(s.influence, 8);
        assert_eq!(s.stability, 12);
        assert!(s.play(Rescue).is_none());
        assert_eq!(s.play(Decline).unwrap().phase, Phase::Discard);
    }

    #[test]
    fn reform_requires_a_policy_and_is_once_per_game() {
        assert!(State::START.play(Reform).is_none());
        let s = State::START.play(Policy).unwrap().play(Reform).unwrap();
        assert_eq!(s.influence, 7);
        assert!(s.play(Policy).unwrap().play(Reform).is_none());
    }
}
