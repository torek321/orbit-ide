use chrono::{DateTime, Datelike, FixedOffset, Timelike, Utc};

use crate::types::{ScheduleKind, ScheduledTask, ScheduledTaskState};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CronSchedule {
    pub minutes: Vec<u32>,
    pub hours: Vec<u32>,
    pub days_of_month: Vec<u32>,
    pub months: Vec<u32>,
    pub days_of_week: Vec<u32>, // 0 = Sunday .. 6 = Saturday
}

impl CronSchedule {
    pub fn parse(expr: &str) -> Result<Self, String> {
        let fields: Vec<&str> = expr.split_whitespace().collect();
        if fields.len() != 5 {
            return Err("La expresión cron debe tener 5 campos: min hora día mes día_semana".to_string());
        }
        Ok(Self {
            minutes: parse_field(fields[0], 0, 59, false)?,
            hours: parse_field(fields[1], 0, 23, false)?,
            days_of_month: parse_field(fields[2], 1, 31, false)?,
            months: parse_field(fields[3], 1, 12, false)?,
            days_of_week: parse_field(fields[4], 0, 6, true)?,
        })
    }

    pub fn matches(&self, dt: &DateTime<FixedOffset>) -> bool {
        let dow = dt.weekday().num_days_from_sunday();
        self.minutes.contains(&dt.minute())
            && self.hours.contains(&dt.hour())
            && self.days_of_month.contains(&dt.day())
            && self.months.contains(&dt.month())
            && self.days_of_week.contains(&dow)
    }
}

fn parse_field(field: &str, min: u32, max: u32, is_dow: bool) -> Result<Vec<u32>, String> {
    let mut values = Vec::new();
    for part in field.split(',') {
        let part = part.trim();
        let (range_str, step) = if let Some((r, s)) = part.split_once('/') {
            let st: u32 = s.parse().map_err(|_| format!("Paso cron inválido: '{s}'"))?;
            if st == 0 {
                return Err("El paso cron no puede ser 0".to_string());
            }
            (r, st)
        } else {
            (part, 1)
        };

        let (start, end) = if range_str == "*" {
            (min, max)
        } else if let Some((a, b)) = range_str.split_once('-') {
            let mut s: u32 = a.parse().map_err(|_| format!("Valor cron inválido: '{a}'"))?;
            let mut e: u32 = b.parse().map_err(|_| format!("Valor cron inválido: '{b}'"))?;
            if is_dow && s == 7 {
                s = 0;
            }
            if is_dow && e == 7 {
                e = 0;
            }
            if s < min || e > max || s > e {
                return Err(format!("Rango fuera de límites [{min}-{max}]: '{range_str}'"));
            }
            (s, e)
        } else {
            let mut v: u32 = range_str
                .parse()
                .map_err(|_| format!("Valor cron inválido: '{range_str}'"))?;
            if is_dow && v == 7 {
                v = 0;
            }
            if v < min || v > max {
                return Err(format!("Valor fuera de límites [{min}-{max}]: {v}"));
            }
            (v, v)
        };

        let mut cur = start;
        while cur <= end {
            if !values.contains(&cur) {
                values.push(cur);
            }
            cur = cur.saturating_add(step);
            if step == 0 {
                break;
            }
        }
    }
    values.sort();
    Ok(values)
}

/// Resolve common IANA names or `±HH:MM` offsets into a FixedOffset.
pub fn resolve_tz_offset(tz: &str) -> FixedOffset {
    let t = tz.trim();
    if let Ok(offset) = t.parse::<FixedOffset>() {
        return offset;
    }
    let hours = match t {
        "UTC" | "GMT" | "Z" => 0,
        "America/Bogota" | "America/Lima" | "America/New_York" | "EST" => -5,
        "America/Mexico_City" | "America/Chicago" | "CST" => -6,
        "America/Denver" | "MST" => -7,
        "America/Los_Angeles" | "PST" => -8,
        "America/Argentina/Buenos_Aires" | "America/Sao_Paulo" => -3,
        "Europe/Madrid" | "Europe/Paris" | "Europe/Berlin" | "CET" => 1,
        "Asia/Tokyo" => 9,
        _ => 0,
    };
    FixedOffset::east_opt(hours * 3600).unwrap_or_else(|| FixedOffset::east_opt(0).unwrap())
}

/// Check if a scheduled task should fire at `now_utc`.
pub fn is_task_due(task: &ScheduledTask, now_utc: DateTime<Utc>) -> bool {
    if task.state != ScheduledTaskState::Active {
        return false;
    }
    match task.kind {
        ScheduleKind::OneOff => {
            if let Some(fire_at) = task.fire_at {
                now_utc >= fire_at && task.last_run.is_none()
            } else {
                false
            }
        }
        ScheduleKind::Cron => {
            let Ok(cron) = CronSchedule::parse(&task.cron_expr) else {
                return false;
            };
            let tz = resolve_tz_offset(&task.timezone);
            let local_now = now_utc.with_timezone(&tz);
            if !cron.matches(&local_now) {
                return false;
            }
            // Prevent double firing within the same minute
            if let Some(last) = task.last_run {
                let last_local = last.with_timezone(&tz);
                if last_local.year() == local_now.year()
                    && last_local.ordinal() == local_now.ordinal()
                    && last_local.hour() == local_now.hour()
                    && last_local.minute() == local_now.minute()
                {
                    return false;
                }
            }
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn parses_5_field_cron_and_matches_timezone() {
        let cron = CronSchedule::parse("30 9 * * 1-5").unwrap();
        // Wednesday 2026-12-30 14:30 UTC == 09:30 America/Bogota (-05:00)
        let utc_dt = Utc.with_ymd_and_hms(2026, 12, 30, 14, 30, 0).unwrap();
        let bogota = resolve_tz_offset("America/Bogota");
        assert!(cron.matches(&utc_dt.with_timezone(&bogota)));
        assert!(!cron.matches(&utc_dt.with_timezone(&resolve_tz_offset("UTC"))));
    }

    #[test]
    fn rejects_invalid_cron_expressions() {
        assert!(CronSchedule::parse("* * *").is_err());
        assert!(CronSchedule::parse("*/0 * * * *").is_err());
        assert!(CronSchedule::parse("75 * * * *").is_err());
    }

    #[test]
    fn one_off_and_cron_dedup_work() {
        let now = Utc.with_ymd_and_hms(2026, 12, 30, 14, 30, 5).unwrap();
        let mut t = ScheduledTask {
            id: "1".into(),
            name: "Ping".into(),
            prompt: "hi".into(),
            project_id: None,
            kind: ScheduleKind::Cron,
            cron_expr: "30 14 * * *".into(),
            fire_at: None,
            timezone: "UTC".into(),
            state: ScheduledTaskState::Active,
            last_run: None,
            last_result: String::new(),
            run_count: 0,
            logs: vec![],
            created_at: now,
        };
        assert!(is_task_due(&t, now));
        t.last_run = Some(now);
        assert!(!is_task_due(&t, now));
    }
}
