//! Prometheus text exposition encoder sketch.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricType {
    Counter,
    Gauge,
    Histogram,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sample {
    pub labels: Vec<(String, String)>,
    pub value: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MetricFamily {
    pub name: String,
    pub help: String,
    pub metric_type: MetricType,
    pub samples: Vec<Sample>,
}

fn type_token(t: MetricType) -> &'static str {
    match t {
        MetricType::Counter => "counter",
        MetricType::Gauge => "gauge",
        MetricType::Histogram => "histogram",
    }
}

fn encode_labels(labels: &[(String, String)]) -> String {
    let mut sorted = labels.to_vec();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    sorted
        .into_iter()
        .map(|(k, v)| format!("{k}=\"{v}\""))
        .collect::<Vec<_>>()
        .join(",")
}

pub fn encode_family(fam: &MetricFamily) -> String {
    let mut out = String::new();
    out.push_str(&format!("# HELP {} {}\n", fam.name, fam.help));
    out.push_str(&format!(
        "# TYPE {} {}\n",
        fam.name,
        type_token(fam.metric_type)
    ));
    for s in &fam.samples {
        let lab = encode_labels(&s.labels);
        if lab.is_empty() {
            out.push_str(&format!("{} {}\n", fam.name, s.value));
        } else {
            out.push_str(&format!("{}{{{}}} {}\n", fam.name, lab, s.value));
        }
    }
    out
}

pub fn encode_all(families: &[MetricFamily]) -> String {
    families.iter().map(encode_family).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_counter_with_labels() {
        let fam = MetricFamily {
            name: "http_requests_total".into(),
            help: "Total HTTP requests.".into(),
            metric_type: MetricType::Counter,
            samples: vec![Sample {
                labels: vec![
                    ("method".into(), "GET".into()),
                    ("code".into(), "200".into()),
                ],
                value: 42.0,
            }],
        };
        let text = encode_family(&fam);
        assert!(text.starts_with("# HELP http_requests_total Total HTTP requests.\n"));
        assert!(text.contains("# TYPE http_requests_total counter\n"));
        assert!(text.contains("http_requests_total{code=\"200\",method=\"GET\"} 42\n"));
    }

    #[test]
    fn encodes_gauge() {
        let fam = MetricFamily {
            name: "up".into(),
            help: "1 if up.".into(),
            metric_type: MetricType::Gauge,
            samples: vec![Sample {
                labels: vec![],
                value: 1.0,
            }],
        };
        assert!(encode_all(&[fam]).contains("up 1\n"));
    }
}
