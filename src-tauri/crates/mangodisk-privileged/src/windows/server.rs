use super::{cpu, security};
use crate::runtime::{now_ms, CapabilityHandler, RequesterIdentity, TaskContext, TaskManager};
use mangodisk_privileged_protocol::{
    self as protocol, Capability, CapabilityRequest, CapabilityStatus, Operation,
    OptimizationAction, ProtocolError, ProtocolErrorCode, Reply, Request, RequestParams, Response,
    TaskResult, SERVICE_NAME,
};
use std::{
    cell::RefCell,
    ffi::OsString,
    io,
    os::windows::io::AsRawHandle,
    rc::Rc,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::windows::named_pipe::{NamedPipeServer, ServerOptions},
    sync::watch,
};
use windows_service::{
    define_windows_service,
    service::{
        ServiceControl, ServiceControlAccept, ServiceExitCode, ServiceState, ServiceStatus,
        ServiceType,
    },
    service_control_handler::{self, ServiceControlHandlerResult},
    service_dispatcher,
};

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
    service_dispatcher::start(SERVICE_NAME, ffi_service_main)?;
    Ok(())
}
define_windows_service!(ffi_service_main, service_main);
fn status(state: ServiceState, code: u32) -> ServiceStatus {
    ServiceStatus {
        service_type: ServiceType::OWN_PROCESS,
        current_state: state,
        controls_accepted: if state == ServiceState::Running {
            ServiceControlAccept::STOP | ServiceControlAccept::SHUTDOWN
        } else {
            ServiceControlAccept::empty()
        },
        exit_code: ServiceExitCode::Win32(code),
        checkpoint: 0,
        wait_hint: Duration::ZERO,
        process_id: None,
    }
}
fn service_main(_arguments: Vec<OsString>) {
    let (stop, receiver) = watch::channel(false);
    let handle = match service_control_handler::register(SERVICE_NAME, move |control| match control
    {
        ServiceControl::Stop | ServiceControl::Shutdown => {
            let _ = stop.send(true);
            ServiceControlHandlerResult::NoError
        }
        ServiceControl::Interrogate => ServiceControlHandlerResult::NoError,
        _ => ServiceControlHandlerResult::NotImplemented,
    }) {
        Ok(handle) => handle,
        Err(_) => return,
    };
    let result = (|| {
        security::allow_process_identity_query()?;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?;
        tokio::task::LocalSet::new().block_on(&runtime, async {
            let pipe = create_pipe(true)?;
            handle
                .set_service_status(status(ServiceState::Running, 0))
                .map_err(io::Error::other)?;
            let tasks = TaskManager::new();
            tasks
                .register_capability(
                    Capability::CpuTemperature,
                    "cpuTemperature",
                    Arc::new(CpuTaskHandler),
                )
                .map_err(|error| io::Error::other(error.message))?;
            tasks
                .register_capability(Capability::Boost, "boost", Arc::new(BoostTaskHandler))
                .map_err(|error| io::Error::other(error.message))?;
            tasks
                .register_capability(
                    Capability::Optimization,
                    "optimization",
                    Arc::new(OptimizationTaskHandler),
                )
                .map_err(|error| io::Error::other(error.message))?;
            super::diagnostics::info(format!(
                "privileged_service_started version={} protocol={}",
                env!("CARGO_PKG_VERSION"),
                protocol::SCHEMA_VERSION
            ));
            serve(pipe, receiver, tasks).await
        })
    })();
    if let Err(error) = &result {
        super::diagnostics::error(format!("privileged_runtime_failed error={error}"));
    }
    let code = result.as_ref().err().map_or(0, |_| 1);
    super::diagnostics::info(format!("privileged_service_stopped exit={code}"));
    let _ = handle.set_service_status(status(ServiceState::Stopped, code));
}
fn create_pipe(first: bool) -> io::Result<NamedPipeServer> {
    // FILE_GENERIC_WRITE includes CREATE_PIPE_INSTANCE. Interactive clients get
    // only data/attribute IO, never permission to create a service pipe instance.
    let descriptor = security::Descriptor::new("D:P(A;;GA;;;SY)(A;;GA;;;BA)(A;;0x120183;;;IU)")?;
    let mut attributes = descriptor.attributes();
    unsafe {
        ServerOptions::new()
            .first_pipe_instance(first)
            .reject_remote_clients(true)
            .max_instances(9)
            .create_with_security_attributes_raw(
                protocol::PIPE_NAME,
                (&mut attributes as *mut windows_sys::Win32::Security::SECURITY_ATTRIBUTES).cast(),
            )
    }
}

struct CpuTaskHandler;
impl CapabilityHandler for CpuTaskHandler {
    fn execute(
        &self,
        request: &CapabilityRequest,
        context: &TaskContext,
    ) -> Result<TaskResult, ProtocolError> {
        if request.capability != Capability::CpuTemperature {
            return Err(ProtocolError::new(
                ProtocolErrorCode::InvalidRequest,
                "capability request does not match handler",
                false,
            ));
        }
        context.stage("reading", Some(10));
        let mut reader = match cpu::Reader::new() {
            Ok(reader) => reader,
            Err(status) => {
                return Ok(TaskResult::CpuTemperature {
                    status,
                    reading: None,
                })
            }
        };
        match reader.read() {
            Ok(reading) => Ok(TaskResult::CpuTemperature {
                status: CapabilityStatus::Ready,
                reading: Some(reading),
            }),
            Err(status) => Ok(TaskResult::CpuTemperature {
                status,
                reading: None,
            }),
        }
    }
}

struct BoostTaskHandler;
impl CapabilityHandler for BoostTaskHandler {
    fn execute(
        &self,
        request: &CapabilityRequest,
        context: &TaskContext,
    ) -> Result<TaskResult, ProtocolError> {
        let boost = request.boost.as_ref().ok_or_else(|| {
            ProtocolError::new(
                ProtocolErrorCode::InvalidRequest,
                "boost request payload is missing",
                false,
            )
        })?;
        if request.capability != Capability::Boost {
            return Err(ProtocolError::new(
                ProtocolErrorCode::InvalidRequest,
                "capability request does not match handler",
                false,
            ));
        }
        if boost.preview {
            context.stage("scanningProcesses", Some(15));
            return Ok(TaskResult::BoostPreview {
                candidates: super::boost::preview(boost, context.requester()),
            });
        }
        context.stage(
            if boost.memory_release {
                "releasingMemory"
            } else {
                "cleaningProcesses"
            },
            Some(15),
        );
        let summary = super::boost::run(boost, context.requester());
        if boost.process_cleanup {
            context.stage("finishing", Some(95));
        }
        Ok(TaskResult::Boost {
            status: summary.status,
            before_memory_load_percent: summary.before_memory_load_percent,
            after_memory_load_percent: summary.after_memory_load_percent,
            before_available_bytes: summary.before_available_bytes,
            after_available_bytes: summary.after_available_bytes,
            total_observed_reduction_bytes: summary.total_observed_reduction_bytes,
            memory_trimmed_processes: summary.memory_trimmed_processes,
            memory_failed_processes: summary.memory_failed_processes,
            process_matched_count: summary.process_matched_count,
            processed_count: summary.processed_count,
            duration_ms: summary.duration_ms,
            verified: summary.verified,
            message: summary.message,
        })
    }
}

struct OptimizationTaskHandler;
impl CapabilityHandler for OptimizationTaskHandler {
    fn execute(
        &self,
        request: &CapabilityRequest,
        context: &TaskContext,
    ) -> Result<TaskResult, ProtocolError> {
        let optimization = request.optimization.as_ref().ok_or_else(|| {
            ProtocolError::new(
                ProtocolErrorCode::InvalidRequest,
                "optimization request payload is missing",
                false,
            )
        })?;
        if request.capability != Capability::Optimization {
            return Err(ProtocolError::new(
                ProtocolErrorCode::InvalidRequest,
                "capability request does not match handler",
                false,
            ));
        }
        let stage = match optimization.action {
            OptimizationAction::Preview => "previewingOptimization",
            OptimizationAction::Apply => "applyingOptimization",
            OptimizationAction::Verify => "verifyingOptimization",
            OptimizationAction::Restore => "restoringOptimization",
        };
        context.stage(stage, Some(15));
        let summary = super::optimization::run(optimization);
        context.stage("finishing", Some(95));
        Ok(TaskResult::Optimization {
            status: summary.status,
            backup_id: summary.backup_id,
            rules: summary.rules,
            verified: summary.verified,
            message: summary.message,
        })
    }
}

#[derive(Default)]
struct CpuState {
    reader: Option<cpu::Reader>,
    last_status: Option<CapabilityStatus>,
    cache: crate::cpu_cache::CpuCache,
}
impl CpuState {
    fn release(&mut self) {
        if self.reader.is_some() {
            super::diagnostics::info("cpu_temperature_idle collector=released");
        }
        self.last_status = None;
        self.reader = None;
        self.cache.release();
    }
    fn read(&mut self) -> Reply {
        let reply = self.cache.read(Instant::now(), || {
            if self.reader.is_none() {
                self.reader = Some(cpu::Reader::new()?);
            }
            let result = self.reader.as_mut().expect("CPU reader initialized").read();
            if result.is_err() {
                self.reader = None;
            }
            result
        });
        if let Reply::CpuTemperature { status, .. } = &reply {
            if self.last_status != Some(*status) {
                super::diagnostics::info(format!(
                    "cpu_temperature_status previous={:?} current={status:?}",
                    self.last_status
                ));
                self.last_status = Some(*status);
            }
        }
        reply
    }
}
async fn idle(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => tokio::time::sleep_until(deadline.into()).await,
        None => std::future::pending::<()>().await,
    }
}
async fn serve(
    mut pipe: NamedPipeServer,
    mut stop: watch::Receiver<bool>,
    tasks: TaskManager,
) -> io::Result<()> {
    let cpu = Rc::new(RefCell::new(CpuState::default()));
    let mut peers = tokio::task::JoinSet::new();
    loop {
        let deadline = cpu.borrow().cache.idle;
        tokio::select! {
            _ = stop.changed() => break,
            _ = idle(deadline) => { cpu.borrow_mut().release(); },
            _ = peers.join_next(), if !peers.is_empty() => {},
            connected = pipe.connect(), if peers.len() < 8 => {
                connected?;
                let next = create_pipe(false)?;
                let mut connected = std::mem::replace(&mut pipe, next);
                let cpu = cpu.clone();
                let tasks = tasks.clone();
                // Keep one listener and at most eight bounded peers. A slow
                // client cannot serialize unrelated clients behind its frame.
                peers.spawn_local(async move {
                    let _ = tokio::time::timeout(
                        Duration::from_millis(750),
                        exchange(&mut connected, &cpu, &tasks),
                    )
                    .await;
                });
            }
        }
    }
    peers.abort_all();
    while peers.join_next().await.is_some() {}
    Ok(())
}
async fn exchange(
    pipe: &mut NamedPipeServer,
    cpu: &RefCell<CpuState>,
    tasks: &TaskManager,
) -> io::Result<()> {
    let length = pipe.read_u32_le().await? as usize;
    protocol::frame_length(length)?;
    let mut body = vec![0; length];
    pipe.read_exact(&mut body).await?;
    let request: Request = serde_json::from_slice(&body).map_err(io::Error::other)?;
    let requester = security::pipe_client_identity(
        pipe.as_raw_handle() as windows_sys::Win32::Foundation::HANDLE,
    );
    let reply = match (request.validate(), requester) {
        (Err(error), _) => Reply::Rejected {
            error: ProtocolError::new(ProtocolErrorCode::InvalidRequest, error.to_string(), false),
        },
        (Ok(()), Ok(requester)) => dispatch(&request, cpu, tasks, &requester),
        (Ok(()), Err(_)) => Reply::Rejected {
            error: ProtocolError::new(
                ProtocolErrorCode::InvalidRequest,
                "client identity could not be verified",
                false,
            ),
        },
    };
    pipe.write_all(&protocol::encode(&Response::new(&request, reply))?)
        .await?;
    Ok(())
}

fn dispatch(
    request: &Request,
    cpu: &RefCell<CpuState>,
    tasks: &TaskManager,
    requester: &RequesterIdentity,
) -> Reply {
    match (&request.operation, &request.params) {
        (Operation::Health, None) => {
            let mut capabilities = tasks.registered_capabilities();
            if !capabilities.contains(&Capability::CpuTemperature) {
                capabilities.push(Capability::CpuTemperature);
            }
            Reply::Health {
                service_version: env!("CARGO_PKG_VERSION").into(),
                protocol_version: protocol::SCHEMA_VERSION,
                capabilities,
                cpu_temperature: if !cpu::supported() {
                    CapabilityStatus::UnsupportedHardware
                } else if !super::deployment::driver_available() {
                    CapabilityStatus::DriverMissing
                } else {
                    CapabilityStatus::Ready
                },
            }
        }
        (Operation::CpuTemperature, None) => cpu.borrow_mut().read(),
        (
            Operation::TaskList,
            Some(RequestParams::TaskList {
                offset,
                limit,
            }),
        ) => {
            let (list, total) = tasks.list_tasks_for(*offset, *limit, requester);
            Reply::TaskList {
                tasks: list,
                total,
            }
        }
        (
            Operation::TaskStatus,
            Some(RequestParams::TaskStatus {
                task_id,
                since_seq,
            }),
        ) => match tasks.task_status_for(task_id, *since_seq, requester) {
            Ok((task, events)) => Reply::TaskStatus { task, events },
            Err(error) => Reply::Rejected { error },
        },
        (
            Operation::TaskResult,
            Some(RequestParams::TaskResult { task_id }),
        ) => match tasks.task_result_for(task_id, requester) {
            Ok((task, result)) => Reply::TaskResult { task, result },
            Err(error) => Reply::Rejected { error },
        },
        (
            Operation::TaskCancel,
            Some(RequestParams::TaskCancel { task_id }),
        ) => {
            if let Err(error) = tasks.cancel_for(task_id, now_ms(), requester) {
                return Reply::Rejected { error };
            }
            match tasks.task_status_for(task_id, 0, requester) {
                Ok((task, events)) => Reply::TaskStatus { task, events },
                Err(error) => Reply::Rejected { error },
            }
        }
        (
            Operation::TaskSubmit,
            Some(RequestParams::TaskSubmit { request: capability }),
        ) => match tasks.submit_for(capability.clone(), now_ms(), requester.clone()) {
            Ok(task) => Reply::TaskAccepted { task },
            Err(error) => Reply::Rejected { error },
        },
        _ => Reply::Rejected {
            error: ProtocolError::new(
                ProtocolErrorCode::InvalidRequest,
                "operation does not match request parameters",
                false,
            ),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boost_handler_is_registered_under_boost_capability() {
        assert_eq!(Capability::Boost.as_str(), "boost");
    }
}
