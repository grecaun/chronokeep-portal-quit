use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all="SCREAMING_SNAKE_CASE")]
pub enum Notification {
    ShuttingDown,
    Restarting,
    HighTemp,
    MaxTemp,
}
