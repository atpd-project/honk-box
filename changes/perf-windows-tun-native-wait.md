Changed

- Drive the Windows Wintun datapath on a dedicated OS thread waiting directly on `WaitForMultipleObjects([read_event, disable_event, wake_event])` with lock-free `try_recv_batch`, bypassing `HandleWait` (`NtAssociateWaitCompletionPacket` + IOCP) and `recv_task_lock` on steady-state RX/TX (`+5.9%` paired 1-stream DL and `-0.59 MiB` Peak Working Set on Windows TUN).
