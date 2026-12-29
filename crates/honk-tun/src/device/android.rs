use super::*;

impl Device for TunDevice {
    queued_device!();

    fn poll_recv(&self, cx: &mut Context<'_>, buf: &mut [u8]) -> Poll<io::Result<usize>> {
        self.inner.poll_recv(cx, buf)
    }

    fn poll_send(&self, cx: &mut Context<'_>, packet: &[u8]) -> Poll<io::Result<usize>> {
        self.inner.poll_send(cx, packet)
    }

    fn bridge_client(&self) -> Option<std::sync::Arc<dyn crate::bridge::Client>> {
        self.queue_client(false)
    }
}
