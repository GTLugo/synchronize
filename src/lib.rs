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

impl InnerSignal {
  /// Wait, and upon signal, set mutex to `true`
  pub fn wait(&self) -> Result<(), MutexError<'_>> {
    self.wait_and_set(true)
  }

  /// Wait, and upon signal, set mutex to the value you want
  pub fn wait_and_set(&self, value: bool) -> Result<(), MutexError<'_>> {
    *self.cvar.wait_while(self.mutex.lock()?, |pending| *pending)? = value;
    Ok(())
  }

  /// Signal all observers by setting mutex to `false`
  pub fn signal(&self) -> Result<(), MutexError<'_>> {
    let mut pending = self.mutex.lock()?;
    if *pending {
      *pending = false;
      self.cvar.notify_all();
    }
    Ok(())
  }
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

  /// Wait, and upon signal, set mutex to `true`
  pub fn wait(&self) -> Result<(), MutexError<'_>> {
    self.0.wait()
  }

  /// Wait, and upon signal, set mutex to the value you want
  pub fn wait_and_set(&self, value: bool) -> Result<(), MutexError<'_>> {
    self.0.wait_and_set(value)
  }

  /// Signal all observers by setting mutex to `false`
  pub fn signal(&self) -> Result<(), MutexError<'_>> {
    self.0.signal()
  }
}

#[derive(Debug, Clone)]
pub struct ConditionalSignal {
  signal: Arc<InnerSignal>,
  should_wait: Arc<Mutex<bool>>,
}

impl Default for ConditionalSignal {
  fn default() -> Self {
    Self {
      signal: Arc::new(InnerSignal::default()),
      should_wait: Arc::new(Mutex::new(true)),
    }
  }
}

impl ConditionalSignal {
  pub fn new() -> Self {
    Self::default()
  }

  /// Wait, and upon signal, set mutex to value of `should_wait`.
  pub fn wait(&self) -> Result<(), MutexError<'_>> {
    let should_wait = *self.should_wait.lock()?;
    self.signal.wait_and_set(should_wait)
  }

  /// Signal all observers by setting mutex to `false`
  pub fn signal(&self) -> Result<(), MutexError<'_>> {
    self.signal.signal()
  }

  pub fn should_wait(&self, value: bool) -> Result<(), MutexError<'_>> {
    *self.should_wait.lock()? = value;
    Ok(())
  }
}
