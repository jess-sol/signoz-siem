use opentelemetry::global;
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::Protocol;
use opentelemetry_otlp::WithExportConfig as _;
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::metrics::SdkMeterProvider;
use opentelemetry_sdk::trace::SdkTracerProvider;

use tracing::Subscriber;
use tracing_subscriber::filter::EnvFilter;
use tracing_subscriber::filter::filter_fn;
use tracing_subscriber::fmt;
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Layer, Registry};

#[derive(Copy, Clone, Debug, Default, clap::ValueEnum)]
pub enum LogStyle {
    #[default]
    Pretty,
    Compact,
    Json,
}

pub fn init_subscriber(verbosity: tracing::Level, log_style: LogStyle) -> ObservabilityGuard {
    let early_subscriber = Registry::default().with(stdout_layer(verbosity, log_style));

    if std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").is_ok() {
        tracing::subscriber::with_default(early_subscriber, || {
            init_otel_subscriber(verbosity, log_style)
        })
    } else {
        early_subscriber.init();
        ObservabilityGuard::None
    }
}

fn stdout_layer<S>(
    verbosity: tracing::Level, log_style: LogStyle,
) -> Box<dyn Layer<S> + Send + Sync + 'static>
where
    S: Subscriber,
    for<'span> S: LookupSpan<'span>,
{
    let env_filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(verbosity.as_str()));

    let fmt_layer = match log_style {
        LogStyle::Pretty => fmt::layer::<S>().pretty().with_writer(std::io::stdout).boxed(),
        LogStyle::Compact => fmt::layer::<S>().compact().with_writer(std::io::stdout).boxed(),
        LogStyle::Json => fmt::layer::<S>().json().with_writer(std::io::stdout).boxed(),
    };

    fmt_layer.with_filter(env_filter).boxed()
}

pub enum ObservabilityGuard {
    Otel {
        tracing_provider: SdkTracerProvider,
        log_provider: SdkLoggerProvider,
        metrics_provider: SdkMeterProvider,
    },
    None,
}

impl ObservabilityGuard {
    pub fn shutdown(self) {
        match self {
            Self::Otel { tracing_provider, log_provider, metrics_provider } => {
                let tracing_result = tracing_provider.shutdown();
                let log_result = log_provider.shutdown();
                let metrics_result = metrics_provider.shutdown();

                // TODO
                tracing_result.unwrap();
                log_result.unwrap();
                metrics_result.unwrap();
            }
            Self::None => {}
        }
    }
}

pub fn init_otel_subscriber(verbosity: tracing::Level, log_style: LogStyle) -> ObservabilityGuard {
    let resource = Resource::builder().with_service_name("signoz-siem").build();

    // Logs
    let log_exporter = opentelemetry_otlp::LogExporter::builder()
        .with_http()
        .with_protocol(Protocol::HttpBinary)
        .build()
        .unwrap();
    let log_provider = SdkLoggerProvider::builder().with_batch_exporter(log_exporter).build();

    // Traces
    let span_exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_protocol(Protocol::HttpBinary)
        .build()
        .unwrap();

    let tracing_provider = SdkTracerProvider::builder()
        .with_batch_exporter(span_exporter)
        .with_resource(resource.clone())
        .build();
    global::set_tracer_provider(tracing_provider.clone());

    // Metrics
    let metric_exporter = opentelemetry_otlp::MetricExporter::builder()
        .with_http()
        .with_protocol(Protocol::HttpBinary)
        .build()
        .unwrap();

    let metrics_provider = SdkMeterProvider::builder()
        .with_periodic_exporter(metric_exporter)
        .with_resource(resource)
        .build();
    global::set_meter_provider(metrics_provider.clone());

    // Configure tracing crate
    let otel_trace_layer =
        tracing_opentelemetry::layer().with_tracer(global::tracer("signoz-siem"));
    let otel_log_layer = OpenTelemetryTracingBridge::new(&log_provider);

    Registry::default()
        .with(otel_trace_layer)
        .with(otel_log_layer.with_filter(filter_fn(|meta| {
            !["hyper", "reqwest"].iter().any(|x| meta.target().starts_with(*x))
        })))
        .with(stdout_layer(verbosity, log_style))
        .init();

    ObservabilityGuard::Otel { tracing_provider, log_provider, metrics_provider }
}
