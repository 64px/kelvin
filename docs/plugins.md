# Plugin trust

A project can carry plugins in `<project>/.kelvin/plugins`. Opening a project runs none of them. A project plugin never starts by itself, also not when its panel opens, and its live preview waits for the first run.

| Plugin | Needs trust |
| --- | --- |
| Built into Kelvin | no |
| In your own plugin folder | no |
| Project, Python | yes. Python is not sandboxed. |
| Project, JavaScript that asks for `files.read`, `files.write`, `network` or `programs.open` | yes |
| Project, JavaScript with design permissions only | no. It works on the open design inside one undo step. |

You give trust in the plugin's panel ("Trust and run") or with `kelvin plugin trust DIR`. Take it back with `kelvin plugin untrust DIR`. `kelvin plugin list` shows the state of each plugin.

Trust covers every file of the plugin folder, the manifest included. Any change takes it back. A copy of the project in another folder asks again.

An agent can write a plugin into the project only, never into your own plugin folder. A project plugin cannot take the id of a built-in plugin.

## Limits

The trust list is a file that you can write, and so can any process or agent with a shell that runs as you. Trust protects you from a project that you did not write. It does not protect you from a process that already runs as you. A local process that changes a plugin file between the check and the run can still get its code run.
