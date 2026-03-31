use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Unknown,
    Applied,
    Screening,
    Interview,
    Offer,
    Rejected,
    Withdrawn,
}

impl Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Status::Unknown => "Unknown",
            Status::Applied => "Applied",
            Status::Screening => "Screening",
            Status::Interview => "Interview",
            Status::Offer => "Offer",
            Status::Rejected => "Rejected",
            Status::Withdrawn => "Withdrawn",
        }
    }
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactInfo {
    pub name: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobApplication {
    pub id: Option<i64>,
    pub thread_id: String,
    pub job_title: Option<String>,
    pub company: Option<String>,
    pub position_role: Option<String>,
    pub where_applied: Option<String>,
    pub date_applied: Option<NaiveDate>,
    pub status: Status,
    pub status_context: Option<String>,
    pub last_contact_date: Option<NaiveDate>,
    pub last_correspondence_summary: Option<String>,
    pub point_of_contact: Option<ContactInfo>,
    pub follow_up_tasks: Vec<String>,
}
