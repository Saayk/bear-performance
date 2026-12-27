//! Bear Performance — by Bear Client · developed by Saayk · MIT License
//!
//! Network center (port of network.cjs): router latency, a DNS benchmark against the big public
//! resolvers, and the adapters a DNS change applies to (the change itself goes through the engine).

use crate::sys::{self, Res};
use serde_json::{json, Value};

pub struct Resolver {
    pub id: &'static str,
    pub name: &'static str,
    pub servers: [&'static str; 2],
}

pub const RESOLVERS: &[Resolver] = &[
    Resolver { id: "cloudflare", name: "Cloudflare", servers: ["1.1.1.1", "1.0.0.1"] },
    Resolver { id: "google", name: "Google", servers: ["8.8.8.8", "8.8.4.4"] },
    Resolver { id: "quad9", name: "Quad9", servers: ["9.9.9.9", "149.112.112.112"] },
    Resolver { id: "opendns", name: "OpenDNS", servers: ["208.67.222.222", "208.67.220.220"] },
    Resolver { id: "adguard", name: "AdGuard", servers: ["94.140.14.14", "94.140.15.15"] },
];

const DOMAINS: &[&str] = &["google.com", "youtube.com", "discord.com", "riotgames.com", "epicgames.com", "steampowered.com", "microsoft.com", "minecraft.net", "twitch.tv", "cloudflare.com"];

pub fn probe_gateway() -> Res<Value> {
    sys::ps(
        r#"
    $route = Get-NetRoute -DestinationPrefix '0.0.0.0/0' -AddressFamily IPv4 -ErrorAction SilentlyContinue |
      Where-Object { $_.NextHop -ne '0.0.0.0' } | Sort-Object @{Expression={$_.RouteMetric + $_.InterfaceMetric}} | Select-Object -First 1
    if (-not $route) { 'null'; return }
    $ping = New-Object System.Net.NetworkInformation.Ping
    try {
      $latency = @(for ($i=0; $i -lt 8; $i++) { $reply = $ping.Send($route.NextHop, 700); if ($reply.Status -eq 'Success') { $reply.RoundtripTime } })
      ConvertTo-Json -Compress -InputObject @{ gateway = $route.NextHop; sent = 8; latency = $latency }
    } finally { $ping.Dispose() }"#,
        30,
    )
}

/// Adapters carrying the default route, with their current IPv4 DNS. VPN tunnels (PPP, WireGuard and
/// other virtual types) are left out: a public DNS there breaks the VPN.
fn active_adapters() -> Vec<Value> {
    let rows = sys::ps(
        r#"
    $idx = @(Get-NetRoute -DestinationPrefix '0.0.0.0/0' -AddressFamily IPv4 -ErrorAction SilentlyContinue | Where-Object { $_.NextHop -ne '0.0.0.0' } | ForEach-Object { $_.InterfaceIndex }) | Select-Object -Unique
    $out = foreach ($a in Get-NetAdapter | Where-Object { $_.Status -eq 'Up' -and $idx -contains $_.ifIndex -and @(23, 53, 131) -notcontains [int]$_.InterfaceType }) {
      $dns = (Get-DnsClientServerAddress -InterfaceIndex $a.ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue).ServerAddresses
      @{ index = $a.ifIndex; guid = [string]$a.InterfaceGuid; name = $a.Name; dns = @($dns) }
    }
    ConvertTo-Json -Compress -Depth 4 -InputObject @($out)"#,
        30,
    );
    match rows {
        Ok(Value::Array(a)) => a,
        _ => Vec::new(),
    }
}

fn is_ipv4(text: &str) -> bool {
    let parts: Vec<&str> = text.split('.').collect();
    parts.len() == 4 && parts.iter().all(|p| !p.is_empty() && p.len() <= 3 && p.chars().all(|c| c.is_ascii_digit()))
}

/// Median lookup time per resolver (ms) over popular names, 2 rounds; plus the current DNS.
pub fn benchmark_dns() -> Res<Value> {
    let adapters = active_adapters();
    let current: Vec<String> = adapters
        .first()
        .and_then(|a| a["dns"].as_array())
        .map(|d| d.iter().filter_map(|x| x.as_str()).filter(|x| is_ipv4(x)).map(String::from).collect())
        .unwrap_or_default();
    let mut candidates: Vec<(String, String, Vec<String>)> = RESOLVERS.iter().map(|r| (r.id.into(), r.name.into(), r.servers.iter().map(|s| s.to_string()).collect())).collect();
    if !current.is_empty() && !RESOLVERS.iter().any(|r| r.servers[0] == current[0]) {
        candidates.insert(0, ("current".into(), "Actual".into(), current.iter().take(2).cloned().collect()));
    }
    let list = serde_json::to_string(&candidates.iter().map(|c| &c.2[0]).collect::<Vec<_>>()).unwrap();
    let domains = serde_json::to_string(DOMAINS).unwrap();
    let results = sys::ps(
        &format!(
            r#"
    $servers = ConvertFrom-Json {}; $domains = ConvertFrom-Json {}
    $out = @{{}}
    foreach ($s in $servers) {{
      $times = New-Object System.Collections.Generic.List[double]; $fail = 0
      foreach ($round in 1..2) {{ foreach ($d in $domains) {{
        $w = [Diagnostics.Stopwatch]::StartNew()
        try {{ [void](Resolve-DnsName -Name $d -Server $s -Type A -DnsOnly -NoHostsFile -QuickTimeout -ErrorAction Stop); $w.Stop(); $times.Add($w.Elapsed.TotalMilliseconds) }} catch {{ $fail++ }}
      }} }}
      $sorted = @($times | Sort-Object)
      $median = if ($sorted.Count) {{ $sorted[[int][Math]::Floor($sorted.Count / 2)] }} else {{ $null }}
      $out[$s] = @{{ median = $median; failed = $fail; total = $domains.Count * 2 }}
    }}
    ConvertTo-Json -Compress -Depth 4 -InputObject $out"#,
            sys::quote(&list),
            sys::quote(&domains)
        ),
        120,
    )?;
    let total = DOMAINS.len() * 2;
    let rows: Vec<Value> = candidates
        .iter()
        .map(|(id, name, servers)| {
            let r = &results[&servers[0]];
            json!({ "id": id, "name": name, "servers": servers, "median": r["median"], "failed": r["failed"].as_u64().unwrap_or(total as u64), "total": total })
        })
        .collect();
    let best = rows
        .iter()
        .filter(|r| r["median"].is_number() && r["failed"].as_u64().unwrap_or(99) <= 2)
        .min_by(|a, b| a["median"].as_f64().unwrap_or(f64::MAX).total_cmp(&b["median"].as_f64().unwrap_or(f64::MAX)))
        .map(|r| r["id"].clone());
    let adapters_view: Vec<Value> = adapters.iter().map(|a| json!({ "name": a["name"], "dns": a["dns"] })).collect();
    Ok(json!({ "rows": rows, "best": best, "current": current, "adapters": adapters_view }))
}

/// Does this DNS server answer from here? Some providers and networks (hotels, schools, a few ISPs) block
/// public DNS: switching to one there leaves the PC without internet.
pub fn answers(server: &str) -> bool {
    let script = format!(
        "$ok = 0; $bad = 0; foreach ($d in 'google.com','microsoft.com','cloudflare.com') {{ try {{ [void](Resolve-DnsName -Name $d -Server {} -Type A -DnsOnly -NoHostsFile -QuickTimeout -ErrorAction Stop); $ok++ }} catch {{ $bad++; if ($bad -ge 2) {{ break }} }} }}; ConvertTo-Json ($ok -ge 2)",
        sys::quote(server)
    );
    sys::ps(&script, 40).ok() == Some(Value::Bool(true))
}

/// One engine "dns" op per active adapter.
pub fn dns_ops(servers: &[&str]) -> Res<Vec<Value>> {
    let adapters = active_adapters();
    if adapters.is_empty() {
        return Err("no-adapter".into());
    }
    Ok(adapters
        .iter()
        .map(|a| json!({ "kind": "dns", "index": a["index"], "guid": a["guid"].as_str().unwrap_or("").to_lowercase(), "name": a["name"], "servers": servers }))
        .collect())
}
