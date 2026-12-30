"""Disposable Ubuntu VM only. Register Polkit's own text agent for this login session."""
from ctypes import CDLL, c_int, c_void_p as ptr
import os

assert os.getuid() == 20000 and os.path.exists("/rhk-prepare")
agent = CDLL("libpolkit-agent-1.so.0")

def call(name, args, *values):
    fn = getattr(agent, name)
    fn.argtypes = args
    fn.restype = ptr
    value = fn(*values)
    assert value, name
    return value

session = call("polkit_unix_session_new_for_process_sync", [c_int, ptr, ptr], os.getpid(), None, None)
listener = call("polkit_agent_text_listener_new", [ptr, ptr], None, None)
registration = call("polkit_agent_listener_register", [ptr, c_int, ptr, ptr, ptr, ptr],
                    listener, 0, session, None, None, None)
loop = call("g_main_loop_new", [ptr, c_int], None, 0)
print("SESSION_AGENT_READY", flush=True)
agent.g_main_loop_run.argtypes = [ptr]
agent.g_main_loop_run.restype = None
agent.g_main_loop_run(loop)
