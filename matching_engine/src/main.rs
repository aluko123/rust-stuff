#[derive(Debug, PartialEq)]
pub enum MatchStatus {
    Pending,
    Accepted,
    Rejected,
}

#[derive(Debug, PartialEq)]
pub enum MatchGrade {
    Perfect,
    Partial,
    Rejected,
}

#[derive(Debug, PartialEq)]
pub struct Profile {
    pub id: u64,
    pub skills: Vec<String>,
    pub status: MatchStatus,
    pub special_req: Option<String>,
    pub experience_years: u32,
}

pub trait Matchable {
    fn match_profile(&self, other: &Self) -> MatchGrade;
}

impl Matchable for Profile {
    fn match_profile(&self, other: &Profile) -> MatchGrade {
        let shared_skills = self
            .skills
            .iter()
            .filter(|s| other.skills.contains(s))
            .count();

        let exp_diff = self.experience_years.abs_diff(other.experience_years);

        match (shared_skills, exp_diff) {
            (3.., 0..=2) => MatchGrade::Perfect,
            (1..=2, _) => MatchGrade::Partial,
            (3.., 3..) => MatchGrade::Partial,
            _ => MatchGrade::Rejected,
        }
    }
}

fn main() {
    let candidate_1 = Profile {
        id: 101,
        skills: vec![
            String::from("Rust"),
            String::from("Systems"),
            String::from("RL"),
            String::from("Web Development"),
            String::from("Machine Learning"),
        ],
        status: MatchStatus::Pending,
        special_req: None,
        experience_years: 5,
    };

    let candidate_2 = Profile {
        id: 102,
        skills: vec![
            String::from("RL"),
            String::from("Rust"),
            String::from("Web Development"),
        ],
        status: MatchStatus::Pending,
        special_req: Some(String::from("Needs remote work")),
        experience_years: 4,
    };

    let candidate_3 = Profile {
        id: 103,
        skills: vec![String::from("Golang"), String::from("RL")],
        status: MatchStatus::Pending,
        special_req: None,
        experience_years: 10,
    };

    let candidate_4 = Profile {
        id: 104,
        skills: vec![String::from("Java"), String::from("Machine Learning")],
        status: MatchStatus::Pending,
        special_req: Some(String::from("Needs on-site work")),
        experience_years: 8,
    };

    let match_1_and_2 = candidate_1.match_profile(&candidate_2);
    let match_2_and_3 = candidate_2.match_profile(&candidate_3);
    let match_3_and_4 = candidate_3.match_profile(&candidate_4);
    let match_1_and_4 = candidate_1.match_profile(&candidate_4);
    let match_2_and_4 = candidate_2.match_profile(&candidate_4);
    let match_1_and_3 = candidate_1.match_profile(&candidate_3);

    println!("Match between candidate 1 and 2: {:#?}", match_1_and_2);
    println!("Match between candidate 2 and 3: {:#?}", match_2_and_3);
    println!("Match between candidate 3 and 4: {:#?}", match_3_and_4);
    println!("Match between candidate 1 and 3: {:#?}", match_1_and_3);
    println!("Match between candidate 1 and 4: {:#?}", match_1_and_4);
    println!("Match between candidate 2 and 4: {:#?}", match_2_and_4);
}
