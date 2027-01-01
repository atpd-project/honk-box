//! Parallel verification of the TC programs and, at startup, the links attached
//! while it runs.

use std::collections::HashMap;
use std::os::fd::{AsFd, AsRawFd, OwnedFd};

use aya::Ebpf;
use aya::programs::{ProgramError, SchedClassifier};

use super::{
    link_create, link_update, link_with_fd, load_sched_classifier, load_tcx_placeholder,
    raise_thread_priority, record_create_result, with_link_id,
};
use crate::ebpf::interface::{ApplyReport, Binding, Direction, OwnedLink, TcAttachMode, TcProgram};
use crate::ebpf::real::routing::Target;
use crate::ebpf::real::{InternalTcLink, attach_internal_tc_fd, programs, routing};

/// A verified TC variant with the routing extension targets it carries.
pub struct PreparedTcProgram {
    pub(in crate::ebpf::real) program: TcProgram,
    pub(in crate::ebpf::real) fd: OwnedFd,
    pub routing: Option<[Target; 2]>,
}

impl PreparedTcProgram {
    fn load_classifier_cached(
        program: TcProgram,
        classifier: &mut SchedClassifier,
        target_cache: &routing::TargetBtfCache,
    ) -> anyhow::Result<Self> {
        let fd = load_sched_classifier(classifier, program.name())?;
        let routing = if program.routes() {
            Some(routing::prepare_targets_cached(classifier, target_cache)?)
        } else {
            None
        };
        Ok(Self {
            program,
            fd,
            routing,
        })
    }
}

enum VerifyTask<'a> {
    Tc {
        slot: usize,
        program: TcProgram,
        classifier: &'a mut SchedClassifier,
    },
    Extra {
        name: &'static str,
        program: &'a mut aya::programs::Program,
    },
}

fn load_extra_program(
    name: &str,
    prog: &mut aya::programs::Program,
) -> anyhow::Result<Option<OwnedFd>> {
    use aya::programs::Program;

    let mut tc_fd = None;
    let res = match prog {
        Program::SchedClassifier(p) => {
            let r = p.load();
            if matches!(r, Ok(()) | Err(ProgramError::AlreadyLoaded))
                && (name == "dae0_ingress" || name == "dae0peer_ingress")
            {
                tc_fd = Some(p.fd()?.as_fd().try_clone_to_owned()?);
            }
            r
        }
        Program::CgroupSock(p) => p.load(),
        Program::CgroupSockAddr(p) => p.load(),
        Program::SockOps(p) => p.load(),
        Program::SkLookup(p) => p.load(),
        _ => anyhow::bail!("unsupported preloaded program type '{name}'"),
    };
    match res {
        Ok(()) | Err(ProgramError::AlreadyLoaded) => Ok(tc_fd),
        Err(error) => Err(anyhow::Error::new(error)),
    }
}

pub(in crate::ebpf::real) struct StartupPrebindPlan {
    pub mode: TcAttachMode,
    pub dae0_ifindex: u32,
    pub dae0peer_ifindex: u32,
    pub bindings: Vec<Binding>,
    pub daens_setup: Option<std::thread::JoinHandle<anyhow::Result<()>>>,
    pub held: Option<HeldLinks>,
}

type DaensSetup = std::thread::JoinHandle<anyhow::Result<()>>;
type HeldLink = std::sync::mpsc::Receiver<Option<OwnedFd>>;

/// TCX links created ahead of verification, each running a pass-through
/// placeholder. Every TCX attach holds rtnl through its own RCU grace period, so
/// creates serialize however many threads issue them; one thread started before
/// the ELF load finishes them while the programs verify. Dropping this joins the
/// thread, and every link nobody received is closed, detaching its placeholder.
pub(in crate::ebpf::real) struct HeldLinks {
    placeholder: std::sync::Arc<OwnedFd>,
    paused: std::sync::Arc<std::sync::atomic::AtomicBool>,
    dae0: Option<HeldLink>,
    dae0peer: Option<std::sync::mpsc::Receiver<(anyhow::Result<()>, Option<OwnedFd>)>>,
    bindings: Vec<Option<HeldLink>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl HeldLinks {
    /// Starts creating placeholder links for `dae0`, then every binding, with
    /// `dae0peer` between them as soon as `daens_setup` (which this takes)
    /// finishes.
    pub(in crate::ebpf::real) fn spawn(
        dae0_ifindex: u32,
        dae0peer_ifindex: u32,
        bindings: &[Binding],
        daens_setup: &mut Option<DaensSetup>,
    ) -> Option<Self> {
        let placeholder = load_tcx_placeholder()
            .inspect_err(|error| tracing::debug!(%error, "TCX placeholder unavailable"))
            .ok()?;
        let placeholder = std::sync::Arc::new(placeholder);
        let (dae0_tx, dae0) = std::sync::mpsc::channel();
        let (peer_tx, dae0peer) = std::sync::mpsc::channel();
        let setup = daens_setup.take();
        let has_daens = setup.is_some();
        let (targets, receivers): (Vec<_>, Vec<_>) = bindings
            .iter()
            .map(|binding| {
                let (tx, rx) = std::sync::mpsc::channel();
                ((binding.ifindex.get(), binding.direction, tx), Some(rx))
            })
            .unzip();
        let hold = std::sync::Arc::clone(&placeholder);
        let paused = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let gate = std::sync::Arc::clone(&paused);
        let thread = std::thread::Builder::new()
            .name("honk-tcx-hold".into())
            .spawn(move || {
                let create = |ifindex, direction| {
                    while gate.load(std::sync::atomic::Ordering::Acquire) {
                        std::thread::park();
                    }
                    link_create(&hold, ifindex, direction).ok()
                };
                let hold_peer = |setup| {
                    let setup = join_daens_setup(setup);
                    let link = setup.is_ok().then(|| {
                        crate::daens::with_daens_netns("hold dae0peer_ingress", || {
                            Ok(create(dae0peer_ifindex, Direction::Ingress))
                        })
                        .ok()
                        .flatten()
                    });
                    let _ = peer_tx.send((setup, link.flatten()));
                };
                let mut setup = setup;
                if setup.is_some() {
                    let _ = dae0_tx.send(create(dae0_ifindex, Direction::Ingress));
                }
                for (ifindex, direction, tx) in targets {
                    if let Some(ready) = setup.take_if(|setup| setup.is_finished()) {
                        hold_peer(ready);
                    }
                    let _ = tx.send(create(ifindex, direction));
                }
                if let Some(setup) = setup {
                    hold_peer(setup);
                }
            })
            .expect("spawn TCX placeholder thread");
        Some(Self {
            placeholder,
            paused,
            dae0: has_daens.then_some(dae0),
            dae0peer: has_daens.then_some(dae0peer),
            bindings: receivers,
            thread: Some(thread),
        })
    }

    /// Holds new link creates back until the guard drops: TCX attaches running
    /// alongside the ELF load slowed it from about 9 ms to 15-19 ms, measured
    /// before startup presized the descriptor table.
    pub(in crate::ebpf::real) fn pause(&self) -> impl Drop + '_ {
        self.paused
            .store(true, std::sync::atomic::Ordering::Release);
        PauseGuard(self)
    }

    fn resume(&self) {
        self.paused
            .store(false, std::sync::atomic::Ordering::Release);
        if let Some(thread) = &self.thread {
            thread.thread().unpark();
        }
    }
}

struct PauseGuard<'a>(&'a HeldLinks);

impl Drop for PauseGuard<'_> {
    fn drop(&mut self) {
        self.0.resume();
    }
}

impl Drop for HeldLinks {
    fn drop(&mut self) {
        self.resume();
        self.dae0 = None;
        self.dae0peer = None;
        self.bindings.clear();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The startup binder, still creating links after verification returns so the
/// last attach's RCU grace period overlaps the rest of startup. Dropping it
/// joins the thread, so an aborted startup releases every link it made.
pub struct PendingPrebind {
    handle: Option<std::thread::JoinHandle<StartupPrebindResult>>,
    ready: Option<StartupPrebindResult>,
}

impl PendingPrebind {
    pub(in crate::ebpf::real) fn ready(result: StartupPrebindResult) -> Self {
        Self {
            handle: None,
            ready: Some(result),
        }
    }

    pub(in crate::ebpf::real) fn join(mut self) -> StartupPrebindResult {
        match self.handle.take() {
            Some(handle) => handle.join().expect("eBPF prebind thread panicked"),
            None => self.ready.take().unwrap_or_default(),
        }
    }
}

impl Drop for PendingPrebind {
    fn drop(&mut self) {
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

#[derive(Default)]
pub(in crate::ebpf::real) struct StartupPrebindResult {
    pub dae0_ingress_link: Option<anyhow::Result<InternalTcLink>>,
    pub dae0peer_ingress_link: Option<anyhow::Result<InternalTcLink>>,
    pub daens_setup_result: Option<anyhow::Result<()>>,
    pub daens_setup_remaining: Option<std::thread::JoinHandle<anyhow::Result<()>>>,
    pub created: Vec<(Binding, u32, OwnedLink)>,
    pub failed: Vec<(Binding, anyhow::Error)>,
    pub topology_changed: bool,
}

enum PrebindMsg {
    Tc(TcProgram, OwnedFd),
    Dae0Ingress(OwnedFd),
    Dae0PeerIngress(OwnedFd),
}

/// Verify TC variants (plus optional startup cgroup/aux programs) in parallel
/// across CPU cores so startup does not pay sequential kernel-verifier latency.
pub(in crate::ebpf::real) fn load_tc_and_extras(
    bpf: &mut Ebpf,
    tc_programs: &[TcProgram],
    extras: &[&'static str],
) -> (
    programs::TcProgramBatch,
    HashMap<&'static str, anyhow::Result<()>>,
) {
    let (batch, extra, _) = load_tc_and_extras_with_prebind(bpf, tc_programs, extras, None);
    (batch, extra)
}

pub(in crate::ebpf::real) fn load_tc_and_extras_with_prebind(
    bpf: &mut Ebpf,
    tc_programs: &[TcProgram],
    extras: &[&'static str],
    prebind: Option<StartupPrebindPlan>,
) -> (
    programs::TcProgramBatch,
    HashMap<&'static str, anyhow::Result<()>>,
    Option<PendingPrebind>,
) {
    let mut tc_slots: Vec<Option<anyhow::Result<PreparedTcProgram>>> =
        (0..tc_programs.len()).map(|_| None).collect();
    let mut tasks: Vec<VerifyTask<'_>> = Vec::with_capacity(tc_programs.len() + extras.len());

    for (name, prog) in bpf.programs_mut() {
        if let Some(slot) = tc_programs.iter().position(|p| p.name() == name) {
            match prog.try_into() {
                Ok(classifier) => tasks.push(VerifyTask::Tc {
                    slot,
                    program: tc_programs[slot],
                    classifier,
                }),
                Err(error) => {
                    tc_slots[slot] = Some(Err(anyhow::Error::new(error)));
                }
            }
        } else if let Some(&extra_name) = extras.iter().find(|&&wanted| wanted == name) {
            tasks.push(VerifyTask::Extra {
                name: extra_name,
                program: prog,
            });
        }
    }

    // TCX attaches serialize on rtnl, one RCU grace period each, so the binder
    // queue must start early: the tiny dae0peer hook verifies first, then the
    // heaviest verifies, then the remaining hooks the binder attaches meanwhile.
    tasks.sort_by_key(|task| match task {
        VerifyTask::Extra { name, .. } if *name == "dae0peer_ingress" => 0u8,
        VerifyTask::Tc { program, .. } if program.routes() => 1u8,
        VerifyTask::Extra { name, .. } if *name == "dae0_ingress" => 2u8,
        VerifyTask::Tc { .. } => 3u8,
        VerifyTask::Extra { .. } => 4u8,
    });

    let task_count = tasks.len();
    let tc_done = parking_lot::Mutex::new(&mut tc_slots);
    let extra_done = parking_lot::Mutex::new(HashMap::with_capacity(extras.len()));
    let timings = parking_lot::Mutex::new(Vec::<(&'static str, f64)>::with_capacity(task_count));
    let phase_t0 = std::time::Instant::now();
    let target_btf_cache: routing::TargetBtfCache = parking_lot::Mutex::new(None);
    // `tx` is declared after `pending` so it drops first on unwind: joining
    // the binder while its sender lives would hang.
    let (pending, tx) = match prebind {
        Some(ctx) => {
            let (tx, rx) = std::sync::mpsc::channel::<PrebindMsg>();
            let handle = std::thread::Builder::new()
                .name("honk-prebind".into())
                .spawn(move || {
                    raise_thread_priority();
                    run_prebind_loop(ctx, rx)
                })
                .expect("spawn eBPF prebind thread");
            let pending = PendingPrebind {
                handle: Some(handle),
                ready: None,
            };
            (Some(pending), Some(tx))
        }
        None => (None, None),
    };
    {
        let run_task =
            |task: VerifyTask<'_>, tx: Option<&std::sync::mpsc::Sender<PrebindMsg>>| match task {
                VerifyTask::Tc {
                    slot,
                    program,
                    classifier,
                } => {
                    let t0 = std::time::Instant::now();
                    let res = PreparedTcProgram::load_classifier_cached(
                        program,
                        classifier,
                        &target_btf_cache,
                    );
                    record_verify(&timings, program.name(), phase_t0, t0);
                    if let (Some(tx), Ok(prepared)) = (tx, &res)
                        && let Ok(fd) = prepared.fd.try_clone()
                    {
                        let _ = tx.send(PrebindMsg::Tc(program, fd));
                    }
                    tc_done.lock()[slot] = Some(res);
                }
                VerifyTask::Extra { name, program } => {
                    let t0 = std::time::Instant::now();
                    let res = load_extra_program(name, program);
                    record_verify(&timings, name, phase_t0, t0);
                    let extra_res = match res {
                        Ok(Some(fd)) => {
                            if let Some(tx) = tx {
                                let msg = if name == "dae0_ingress" {
                                    Some(PrebindMsg::Dae0Ingress(fd))
                                } else if name == "dae0peer_ingress" {
                                    Some(PrebindMsg::Dae0PeerIngress(fd))
                                } else {
                                    None
                                };
                                if let Some(msg) = msg {
                                    let _ = tx.send(msg);
                                }
                            }
                            Ok(())
                        }
                        Ok(None) => Ok(()),
                        Err(err) => Err(err),
                    };
                    extra_done.lock().insert(name, extra_res);
                }
            };

        if task_count <= 1 {
            for task in tasks {
                run_task(task, tx.as_ref());
            }
        } else {
            let workers = std::thread::available_parallelism()
                .map_or(4, |n| n.get())
                .clamp(2, 8)
                .min(task_count);
            let queue = parking_lot::Mutex::new(tasks.into_iter());
            let tx_ref = tx.as_ref();
            let queue_ref = &queue;
            let run_task_ref = &run_task;
            std::thread::scope(|ws| {
                for _ in 0..workers {
                    ws.spawn(move || {
                        while let Some(task) = {
                            let mut guard = queue_ref.lock();
                            guard.next()
                        } {
                            run_task_ref(task, tx_ref);
                        }
                    });
                }
            });
        }
    }
    drop(tx);
    let verify_wall_ms = phase_t0.elapsed().as_secs_f64() * 1000.0;

    let timings = timings.into_inner();
    if let Some((slowest_prog, slowest_ms)) =
        timings.iter().max_by(|a, b| a.1.total_cmp(&b.1)).copied()
    {
        let cpu_ms: f64 = timings.iter().map(|(_, ms)| ms).sum();
        tracing::info!(
            slowest_prog,
            slowest_ms = format_args!("{slowest_ms:.1}"),
            wall_ms = format_args!("{verify_wall_ms:.1}"),
            sum_ms = format_args!("{cpu_ms:.1}"),
            programs = task_count,
            "eBPF parallel verification finished"
        );
    }

    let batch = tc_programs
        .iter()
        .enumerate()
        .map(|(slot, &program)| {
            let result = tc_slots[slot].take().unwrap_or_else(|| {
                Err(anyhow::anyhow!("TC program '{}' not found", program.name()))
            });
            (program, result)
        })
        .collect();
    (batch, extra_done.into_inner(), pending)
}

fn record_verify(
    timings: &parking_lot::Mutex<Vec<(&'static str, f64)>>,
    name: &'static str,
    phase_t0: std::time::Instant,
    t0: std::time::Instant,
) {
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    tracing::debug!(
        program = name,
        start_ms = format_args!("{:.1}", (t0 - phase_t0).as_secs_f64() * 1000.0),
        ms = format_args!("{ms:.1}"),
        "eBPF program verified"
    );
    timings.lock().push((name, ms));
}

enum PrebindDone {
    Dae0(anyhow::Result<InternalTcLink>),
    Dae0Peer(
        Option<anyhow::Result<()>>,
        Option<anyhow::Result<InternalTcLink>>,
    ),
    Tc(Binding, anyhow::Result<OwnedLink>),
}

/// Attaches each program as soon as it verifies. TCX attaches run on their own
/// threads: each waits out an RCU grace period, and concurrent waits share one.
/// With [`HeldLinks`], an in-place update swaps each verified program into its
/// placeholder link without another grace period.
fn run_prebind_loop(
    mut ctx: StartupPrebindPlan,
    rx: std::sync::mpsc::Receiver<PrebindMsg>,
) -> StartupPrebindResult {
    let mut result = StartupPrebindResult::default();
    let mut report = ApplyReport::default();
    let mut held = ctx.held.take();
    let has_daens =
        ctx.daens_setup.is_some() || held.as_ref().is_some_and(|h| h.dae0peer.is_some());
    let parallel = ctx.mode == TcAttachMode::Tcx;
    let (mode, dae0_ifindex, dae0peer_ifindex) = (ctx.mode, ctx.dae0_ifindex, ctx.dae0peer_ifindex);
    let placeholder = held.as_ref().map(|h| std::sync::Arc::clone(&h.placeholder));
    let placeholder = placeholder.as_deref();
    let receive = |link: Option<HeldLink>| link.and_then(|link| link.recv().ok().flatten());

    let done = std::thread::scope(|s| {
        let mut running = Vec::new();
        let mut done = Vec::new();
        let mut dae0_held = held.as_mut().and_then(|h| h.dae0.take());
        let mut dae0peer_held = held.as_mut().and_then(|h| h.dae0peer.take());
        for msg in rx {
            match msg {
                PrebindMsg::Dae0Ingress(fd) if has_daens => {
                    let held = dae0_held.take();
                    dispatch(s, parallel, &mut running, &mut done, move || {
                        let t0 = std::time::Instant::now();
                        let held = receive(held);
                        let link = adopt_placeholder(
                            held,
                            placeholder,
                            &fd,
                            InternalTcLink::TcxFd,
                            || {
                                attach_internal_tc_fd(
                                    mode,
                                    &fd,
                                    "dae0_ingress",
                                    dae0_ifindex,
                                    false,
                                )
                            },
                        )
                        .map_err(|error| error.context("attach dae0_ingress"));
                        if link.is_ok() {
                            tracing::info!(
                                ms = format_args!("{:.1}", elapsed_ms(t0)),
                                "dae0_ingress attached and link held"
                            );
                        }
                        PrebindDone::Dae0(link)
                    })
                }
                PrebindMsg::Dae0PeerIngress(fd) if has_daens => {
                    let daens_setup = ctx.daens_setup.take();
                    let held = dae0peer_held.take();
                    dispatch(s, parallel, &mut running, &mut done, move || {
                        let t0 = std::time::Instant::now();
                        let (setup, held) = match held {
                            Some(held) => match held.recv() {
                                Ok((setup, link)) => (Some(setup), link),
                                Err(_) => (
                                    Some(Err(anyhow::anyhow!("TCX placeholder thread stopped"))),
                                    None,
                                ),
                            },
                            None => (daens_setup.map(join_daens_setup), None),
                        };
                        let wait_ms = elapsed_ms(t0);
                        let link = setup.as_ref().is_none_or(Result::is_ok).then(|| {
                            let t0 = std::time::Instant::now();
                            let link = adopt_placeholder(
                                held,
                                placeholder,
                                &fd,
                                InternalTcLink::TcxFd,
                                || {
                                    crate::daens::with_daens_netns(
                                        "attach dae0peer_ingress",
                                        || {
                                            attach_internal_tc_fd(
                                                mode,
                                                &fd,
                                                "dae0peer_ingress",
                                                dae0peer_ifindex,
                                                true,
                                            )
                                        },
                                    )
                                },
                            )
                            .map_err(|error| error.context("attach dae0peer_ingress"));
                            if link.is_ok() {
                                tracing::info!(
                                    daens_wait_ms = format_args!("{wait_ms:.1}"),
                                    ms = format_args!("{:.1}", elapsed_ms(t0)),
                                    "dae0peer_ingress attached and link held"
                                );
                            }
                            link
                        });
                        PrebindDone::Dae0Peer(setup, link)
                    });
                }
                PrebindMsg::Tc(program, fd) => {
                    let fd = std::sync::Arc::new(fd);
                    for (index, binding) in ctx
                        .bindings
                        .iter()
                        .enumerate()
                        .filter(|(_, b)| b.program == program)
                    {
                        let fd = std::sync::Arc::clone(&fd);
                        let held = held
                            .as_mut()
                            .and_then(|h| h.bindings.get_mut(index)?.take());
                        dispatch(s, parallel, &mut running, &mut done, move || {
                            let t0 = std::time::Instant::now();
                            let held = receive(held);
                            let created =
                                adopt_placeholder(held, placeholder, &fd, OwnedLink::Tcx, || {
                                    link_with_fd(mode, &fd, binding)
                                });
                            tracing::debug!(
                                program = binding.program.name(),
                                interface = %binding.interface,
                                ms = format_args!("{:.1}", elapsed_ms(t0)),
                                "startup TC link created"
                            );
                            PrebindDone::Tc(binding.clone(), created)
                        });
                    }
                }
                PrebindMsg::Dae0Ingress(_) | PrebindMsg::Dae0PeerIngress(_) => {}
            }
        }
        // With no dae0peer program to attach, daens setup still reports through
        // the placeholder thread that joined it.
        if let Some(held) = dae0peer_held.take() {
            let setup = held.recv().map_or_else(
                |_| Err(anyhow::anyhow!("TCX placeholder thread stopped")),
                |(setup, _)| setup,
            );
            done.push(PrebindDone::Dae0Peer(Some(setup), None));
        }
        done.extend(
            running
                .into_iter()
                .map(|handle| handle.join().expect("eBPF prebind attach thread panicked")),
        );
        done
    });

    for item in done {
        match item {
            PrebindDone::Dae0(link) => result.dae0_ingress_link = Some(link),
            PrebindDone::Dae0Peer(setup, link) => {
                result.daens_setup_result = setup;
                result.dae0peer_ingress_link = link;
            }
            PrebindDone::Tc(binding, created) => {
                record_create_result(
                    &binding,
                    created.and_then(with_link_id),
                    &mut result.created,
                    &mut report,
                );
            }
        }
    }
    result.daens_setup_remaining = ctx.daens_setup;
    result.failed = report.failed;
    result.topology_changed = report.topology_changed;
    result
}

fn join_daens_setup(handle: DaensSetup) -> anyhow::Result<()> {
    handle
        .join()
        .map_err(|_| anyhow::anyhow!("daens namespace setup thread panicked"))
        .and_then(|inner| inner)
}

/// Swaps `program` into a held placeholder link in place, without another RCU
/// grace period; with no placeholder, or if the swap fails, attaches afresh.
fn adopt_placeholder<T>(
    held: Option<OwnedFd>,
    placeholder: Option<&OwnedFd>,
    program: &OwnedFd,
    wrap: impl FnOnce(OwnedFd) -> T,
    attach: impl FnOnce() -> anyhow::Result<T>,
) -> anyhow::Result<T> {
    if let (Some(link), Some(placeholder)) = (held, placeholder)
        && link_update(
            link.as_raw_fd(),
            program.as_raw_fd(),
            placeholder.as_raw_fd(),
        )
        .is_ok()
    {
        return Ok(wrap(link));
    }
    attach()
}

fn dispatch<'scope>(
    s: &'scope std::thread::Scope<'scope, '_>,
    parallel: bool,
    running: &mut Vec<std::thread::ScopedJoinHandle<'scope, PrebindDone>>,
    done: &mut Vec<PrebindDone>,
    job: impl FnOnce() -> PrebindDone + Send + 'scope,
) {
    if parallel {
        running.push(s.spawn(job));
    } else {
        done.push(job());
    }
}

fn elapsed_ms(t0: std::time::Instant) -> f64 {
    t0.elapsed().as_secs_f64() * 1000.0
}

pub(in crate::ebpf::real) fn load_tc_batch(
    bpf: &mut Ebpf,
    programs: &[TcProgram],
) -> programs::TcProgramBatch {
    load_tc_and_extras(bpf, programs, &[]).0
}
