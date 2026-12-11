use laravel::time::{Timestamp, civil::DateTime};

pub(super) fn resolve(
    published: bool,
    schedule: Option<&str>,
    previous: Option<Timestamp>,
    now: Timestamp,
) -> laravel::Result<Option<Timestamp>> {
    let Some(schedule) = schedule else {
        return Ok(published.then(|| previous.filter(|value| *value <= now).unwrap_or(now)));
    };
    if !published {
        laravel::validation::invalid!(publish_at => "Bật công khai để đặt lịch xuất bản.");
    }
    let timestamp = DateTime::strptime("%Y-%m-%dT%H:%M", schedule)?
        .in_tz("Asia/Ho_Chi_Minh")?
        .timestamp();
    if timestamp <= now {
        if previous == Some(timestamp) {
            return Ok(previous);
        }
        laravel::validation::invalid!(publish_at => "Giờ xuất bản phải ở trong tương lai.");
    }
    if timestamp.as_second() > i64::from(i32::MAX) {
        laravel::validation::invalid!(publish_at => "Giờ xuất bản vượt quá giới hạn lưu trữ.");
    }
    Ok(Some(timestamp))
}

pub(super) fn action(previous: Option<Timestamp>, next: Option<Timestamp>, now: Timestamp) -> Option<&'static str> {
    if previous == next {
        return None;
    }
    match next {
        None => Some("unpublished"),
        Some(value) if value > now => Some("scheduled"),
        Some(_) => Some("published"),
    }
}
