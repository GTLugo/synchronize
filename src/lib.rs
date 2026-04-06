use std::sync::{
  Arc,
  Condvar,
  Mutex,
  MutexGuard,
  PoisonError,
};

type MutexError<'m> = PoisonError<MutexGuard<'m, bool>>;

#[derive(Debug, Default)]
struct InnerSignal {
  mutex: Mutex<bool>,
  cvar: Condvar,
}

#[derive(Debug, Clone)]
pub struct Signal(Arc<InnerSignal>);

impl Default for Signal {
  fn default() -> Self {
    Self(Arc::new(InnerSignal::default()))
  }
}

impl Signal {
  pub fn new() -> Self {
    Self::default()
  }

  pub fn wait(&self) -> Result<(), MutexError<'_>> {
    *self.0.cvar.wait_while(self.0.mutex.lock()?, |signal| !*signal)? = false;
    Ok(())
  }

  pub fn signal(&self) -> Result<(), MutexError<'_>> {
    let mut signal = self.0.mutex.lock()?;
    if !*signal {
      *signal = true;
      self.0.cvar.notify_all();
    }
    Ok(())
  }
}
