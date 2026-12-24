Fixed

- TCP connections of the userspace router (Windows and `tun`) and of server inbounds can now be closed from the dashboard or the API, and switching a group with `interrupt_exist_connections` closes the ones it carried. Before, they were listed but could not be closed. UDP sessions there are still not tracked.
- Closing a connection waits at most 5 seconds. A close that is not confirmed by then is reported as failed instead of blocking the request, a group switch or the shutdown.
- A server inbound no longer goes direct to a domain that did not resolve when IP rules could not be checked for it; the log says how to allow the name. Without IP rules or rule sets, honk no longer looks the domain up before routing.
