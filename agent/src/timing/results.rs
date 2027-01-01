use super::*;

// The result file contains Steam IDs. Only publish fields used by the timing board.
pub(super) fn driver(v: &Value) -> String {
    let name = format!("{} {}", text(&v["firstName"]), text(&v["lastName"]));
    if name.trim().is_empty() {
        text(&v["shortName"])
    } else {
        name.trim().into()
    }
}
fn times(v: &Value) -> Vec<Option<u64>> {
    items(v).take(3).map(ms).collect()
}
fn ms(v: &Value) -> Option<u64> {
    v.as_u64().filter(|&n| n > 0 && n < i32::MAX as u64)
}
pub fn standings(data: &Value) -> Result<Value> {
    let result = &data["sessionResult"];
    let rows = result["leaderBoardLines"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("not a leaderboard"))?;
    ensure!(
        rows.len() <= 512 && matches!(data["sessionType"].as_str(), Some("P" | "Q" | "R")),
        "invalid session"
    );
    let mut laps: BTreeMap<u64, Vec<Value>> = BTreeMap::new();
    for lap in items(&data["laps"]) {
        let Some(id) = lap["carId"].as_u64() else {
            continue;
        };
        let history = laps.entry(id).or_default();
        history.push(json!({"time":ms(&lap["laptime"]),"splits":times(&lap["splits"]),
             "valid":lap["isValidForBest"].as_bool(),"driver":lap["driverIndex"].as_u64(),"number":history.len()+1}));
    }
    let mut cars = Vec::new();
    let mut ids = std::collections::HashSet::new();
    for (pos, row) in rows.iter().enumerate() {
        let car = &row["car"];
        let id = car["carId"]
            .as_u64()
            .ok_or_else(|| anyhow::anyhow!("missing car id"))?;
        ensure!(ids.insert(id), "duplicate car");
        let timing = &row["timing"];
        let drivers = items(&car["drivers"])
            .take(32)
            .map(driver)
            .collect::<Vec<_>>();
        let index = row["currentDriverIndex"].as_u64();
        let mut name = driver(&row["currentDriver"]);
        if name.is_empty() {
            name = index
                .and_then(|i| drivers.get(i as usize))
                .cloned()
                .unwrap_or_default()
        }
        let history = laps.remove(&id).unwrap_or_default();
        let count = timing["lapCount"].as_u64();
        // Keep record order when the export omits laps. Never invent missing lap numbers.
        cars.push(json!({"id":id,"pos":pos+1,"number":car["raceNumber"].as_u64(),"model":car["carModel"].as_u64(),
            "team":text(&car["teamName"]),"cup":car["cupCategory"].as_u64(),"name":name,"drivers":drivers,
            "driverTimes":items(&row["driverTotalTimes"]).take(32).map(Value::as_f64).collect::<Vec<_>>(),
            "missingPit":row["missingMandatoryPitstop"].as_u64(),"total":ms(&timing["totalTime"]),
            "laps":count,"last":ms(&timing["lastLap"]),"best":ms(&timing["bestLap"]),
            "splits":times(&timing["lastSplits"]),"bestSplits":times(&timing["bestSplits"]),"history":history}));
    }
    let penalties=items(&data["penalties"]).chain(items(&data["post_race_penalties"])).map(|p|json!({
        "id":p["carId"].as_u64(),"driver":p["driverIndex"].as_u64(),"reason":text(&p["reason"]),
        "type":text(&p["penalty"]),"value":p["penaltyValue"].as_i64(),
        "lap":p["violationInLap"].as_i64(),"cleared":p["clearedInLap"].as_i64()
    })).collect::<Vec<_>>();
    Ok(
        json!({"track":text(&data["trackName"]),"kind":data["sessionType"],"index":data["sessionIndex"].as_u64(),
        "wet":result["isWetSession"].as_bool().or_else(||result["isWetSession"].as_u64().map(|i|i==1)),
        "cars":cars,"penalties":penalties}),
    )
}
