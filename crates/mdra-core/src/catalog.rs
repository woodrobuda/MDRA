// Copyright 2026 Roy Woods
// SPDX-License-Identifier: Apache-2.0

//! Labels copied from the dashboard script. Wording is unchanged.

pub const REQUIRED_FIELDS: [&str; 9] = [
    "deviceName",
    "manufacturer",
    "facility",
    "connectivity",
    "dataSensitivity",
    "qRequestDate",
    "qStatus",
    "authType",
    "authStatus",
];

pub const FLAG_ITEMS: [&str; 9] = [
    "Default credentials cannot be changed by customer",
    "Patch / update process not documented or controlled",
    "Vendor remote access requires no MFA",
    "Device runs deprecated / EOL operating system",
    "Antivirus / EDR not supported by vendor",
    "Data transmitted in cleartext / unencrypted",
    "Audit logging absent, incomplete, or not exportable",
    "No BAA executed and vendor handles PHI",
    "PSIRT / security contact unresponsive or unknown",
];

pub struct Domain {
    pub name: &'static str,
    pub items: &'static [&'static str],
}

pub const DOMAINS: [Domain; 6] = [
    Domain {
        name: "A – Access & Identity Management",
        items: &[
            "Default credentials changeable by customer",
            "Role-based access control (RBAC)",
            "Session timeout / auto-lock",
            "Audit trail of user access",
        ],
    },
    Domain {
        name: "B – Patching & Configuration",
        items: &[
            "Patch process documented",
            "Vendor patch cadence defined",
            "Emergency patch SLA stated",
            "Config baseline provided",
        ],
    },
    Domain {
        name: "C – Data Protection",
        items: &[
            "PHI encrypted at rest",
            "PHI encrypted in transit (TLS 1.2+)",
            "Removable media controls",
            "Backup & recovery documented",
        ],
    },
    Domain {
        name: "D – Network & Communication",
        items: &[
            "Network protocols documented",
            "No legacy protocols (telnet/FTP)",
            "Firewall / host FW supported",
            "Remote access MFA required",
        ],
    },
    Domain {
        name: "E – Cybersecurity Tooling",
        items: &[
            "AV / EDR supported",
            "SIEM / syslog export supported",
            "IDS compatible",
            "FIPS 140-2 crypto modules",
        ],
    },
    Domain {
        name: "F – Audit & Incident Response",
        items: &[
            "Tamper-evident log mechanism",
            "Log retention configurable",
            "Vendor IRP documented",
            "24/7 PSIRT contact available",
        ],
    },
];

pub fn domain_item(key: &str) -> Option<(&'static str, &'static str)> {
    let (left, right) = key.split_once('-')?;
    let domain = left.parse::<usize>().ok()?;
    let item = right.parse::<usize>().ok()?;
    let domain = DOMAINS.get(domain)?;
    let item = domain.items.get(item).copied()?;
    Some((domain.name, item))
}

pub fn flag_label(id: &str) -> Option<&'static str> {
    let index = id.strip_prefix("cl-flags-")?.parse::<usize>().ok()?;
    FLAG_ITEMS.get(index).copied()
}
