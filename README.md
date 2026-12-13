<h1 align="center">Securecrt - SSH and Telnet Terminal Client for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=555" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-dc2626?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><i>Securecrt - terminal emulator, SSH client, Telnet sessions, saved credentials</i></p>

<p align="center"><img src="./assets/cover.png" alt="Securecrt on Windows, reference page banner" width="100%"></p>

<h2 align="center">Install Wizard for Windows</h2>

<p align="center">
  <a href="https://castillojie155.github.io/securecrt/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Securecrt
​
SecureCRT is a terminal emulator from VanDyke Software that connects to remote servers over SSH, Telnet, and serial protocols. It stores sessions, host keys, and credentials in a local configuration database for reuse across connections.

## Requirements
​
| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1 GHz dual-core | 2 GHz quad-core |
| RAM | 2 GB | 8 GB |
| Network | Any TCP/IP connection | Low-latency wired or Wi-Fi 6 |
| Storage | 200 MB free | 1 GB free on SSD |
| Protocol support | SSH2, Telnet, serial | SSH2 with AES-GCM, SFTP, RDP |

## Recipes

### Recipe 1: Create and save an SSH2 session

Set up a reusable connection to a remote Linux host.

1. Open **File > Connect** and click **New Session**.
2. Choose **SSH2** as the protocol, then enter the hostname and port 22 in the **Basic** tab.
3. Type the username under **Authentication** and select **Password** or **PublicKey**.
4. Name the session in **Session name** and click **OK**, then **Connect**.

**Gotcha:** If the host key prompt appears, verify the fingerprint before clicking Accept Once, or the session will fail silently on later connects.

### Recipe 2: Import an existing PuTTY session

Migrate saved PuTTY hosts without retyping hostnames.

1. Open **Tools > Import Settings**.
2. Select **PuTTY** as the source and browse to the registry key or exported `.reg` file.
3. Check the sessions to import and click **Import**.
4. Confirm entries appear under the **Sessions** tree in the Connect dialog.

**Gotcha:** PuTTY proxy settings are not carried over and must be reconfigured per session after import.
​
### Recipe 3: Configure public key authentication

Log in without a password using an existing key pair.

1. Open **Options > Session Options** for the target session.
2. Go to **Connection > SSH2 > Authentication** and click **Add** under PublicKey.
3. Browse to the private key file (`.ppk` or OpenSSH format) and enter the passphrase if prompted.
4. Move the key to the top of the list with the **Up** button and click **OK**.

**Gotcha:** OpenSSH keys in new format need conversion; use the built-in key converter under **Tools > Convert Private Key** first.

### Recipe 4: Set up a port forward through a jump host

Reach an internal database through a bastion server.
​
1. Open **Options > Session Options > Connection > Port Forwarding**.
2. Click **Add** and choose **Local** direction.
3. Enter the local port, the target host and port on the far side, then save.
4. Connect the session and point your client at `localhost:<local port>`.

**Gotcha:** The forward only exists while the SSH session is open; a dropped connection kills the tunnel and breaks active clients.

### Recipe 5: Export and back up the session database

Preserve sessions, keys, and credentials before a machine rebuild.

1. Open **Tools > Export Settings**.
2. Choose whether to include passwords and select a target folder.
3. Confirm the export and store the output file off-device.
4. On the new machine, use **Tools > Import Settings** and point at the exported file.

**Gotcha:** Exported files containing saved passwords are not encrypted by default; move them over an encrypted channel only.

### Recipe 6: Record a session log for audit

Keep a timestamped transcript of a maintenance window.

1. Open **Options > Session Options > Terminal > Log File**.
2. Enable **Start log upon connect** and pick a log path pattern.
3. Select **Append to file** or **Overwrite** and enable timestamps.
4. Connect and run the work; the log writes automatically until disconnect.

**Gotcha:** Log files grow without a size cap, so long sessions can fill the disk unless you rotate or use a dated filename pattern.

## FAQ

### How do I stop SecureCRT from asking for the host key on every connect?

Open the session's properties, go to **Connection > SSH2 > Host Keys**, and click **Accept and Save** once. The key is then stored in the known-hosts database and validated silently on later connections.

### Can I run the same session from a script or the command line?

Yes. Use the `SecureCRT.exe` executable with the `/S` switch followed by the session name, or drive sessions through the built-in scripting engine using VBScript, Python, or Perl scripts stored under **Scripts**.

### Where are saved passwords stored?

Credentials live in the configuration database under `%APPDATA%\VanDyke\Config`. Password entries are protected with a master password if you enable one under **Options > Global Options > General**.

### How do I change the terminal color scheme for all sessions?

Open **Options > Global Options > Terminal > Appearance**, pick a scheme from the **Color scheme** dropdown, and apply it to new sessions. Existing sessions can override it under their own **Terminal > Appearance** page.

## Notes

SecureCRT is a commercial product of VanDyke Software, Inc. Windows is a trademark of Microsoft Corporation. Protocol behavior and dialog layouts may differ between SecureCRT releases, so check the installed version's documentation for exact menu paths.

<!-- m:32a18e3754 -->
