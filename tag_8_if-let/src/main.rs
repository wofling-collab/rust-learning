fn main() {
    let vip_status_liste = vec![
        Some(101), // Anna hat VIP-Nummer 101
        None,      // Ben ist kein VIP
        Some(102), // Chris hat VIP-Nummer 102
        None,      // Max ist kein VIP
    ];

    let mut vip_nummern = Vec::new();

    for status in vip_status_liste {
        // DEIN CODE HIER:
        // Nutze `if let Some(nummer) = status { ... }`
        // Schiebe die gefundene `nummer` mit `.push(nummer)` in den Vektor `vip_nummern`.
        if let Some(nummer) = status {
            vip_nummern.push(nummer);
        }
        // else{
        //     None
        // }
    }

    // Wunschergebnis: [101, 102]
    println!("Gesammelte VIP-Nummern: {:?}", vip_nummern);
}