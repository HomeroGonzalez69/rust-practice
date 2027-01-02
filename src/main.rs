//functions defined with 'fn' and optional return type after '->', use return when exiting early
fn trip_minutes(ride: u32, transfer: u32) -> u32{
    ride + transfer //adding a semicolon returns () which conflicts with the declared u32 return type
}

fn sum_to(n: u32) -> u64 {
    if n == 0 {
        0
    } else {
        u64::from(n) + sum_to(n-1)
    }
}

fn show(label: &str) {
    println!("[{label}]");
}

fn add_zone(label2: &mut String){
    label2.push_str(" / Zone B");
}



//where execution begins
fn main() { 
    /*  
        A let binding is immutable by default. 
        use let mut when wanting to assign a new value to the same binding
    */

    let rows = 6;
    let seats_per_row = 4;
    let unavailable_seats = 7;
    let capacity = (rows * seats_per_row) - unavailable_seats;

    // identifies a macro invocation
    println!("{capacity} seats"); 


    let gate = "C7";
    print!("Gate {gate}\nBoarding soon | ");
    println!("{:.1} km to walk", 0.85_f64); //defines a float 64 bit and multiplies it by 8
    println!("{:?}", [10,20,30]); // {:?} used for debug output from arrays

    println!("---------------------------");

    let ride_minutes = 18;
    // Leaves an allowance for finding the platform
    let transfer_minutes = 7;
    /* The meeting time is measured from 
    the beginning of the first ride. */
    println!("{}", ride_minutes + transfer_minutes);

    let platform = "4";
    let platform: u32 = platform.parse().expect("platform number"); //not sure what parse does
    let mut remaining = 9;
    remaining -= 2;
    println!("Platform {platform}: {remaining} minutes");

    println!("---------------------------");

    let fare_cents = 275;
    let mut available_rides = 6;
    let used_rides = 3;
    available_rides -= used_rides;
    let spent_cents = fare_cents * used_rides;
    println!("{available_rides} rides left; spent {spent_cents} cents");

    println!("---------------------------");

    let delay: i32 = -3; //signed 32 bit integer
    let travelers: u32 = 12; //unsigned 32 bit integer
    let distance: f64 = 2.75; //floating point 64 bit
    let boarding: bool = false;
    let zone: char = 'B';
    println!("You have a {delay} minute delay, with {travelers} travelers, 
    over a distance of {distance} miles, currently boarding is {boarding}, in zone {zone}");

    println!("---------------------------");

    //use let for a value calculated from run time user input
    //SCREAMING_SNAKE_CASE
    //named compile-time value. Needs an explicit type and an initializer that can be evaluated at compile
    const SECONDS_PER_MINUTE: u32 = 60;
    const CHECK_IN_MINUTES: u32 = 15;
    const CHECK_IN_SECONDS: u32 = CHECK_IN_MINUTES * SECONDS_PER_MINUTE;
    println!("{CHECK_IN_SECONDS} seconds");

    println!("---------------------------");

    //type casting uses 'as', use TryFrom when an integer conversion can report out of range
    let portion = 7.8_f64 as i32;
    let average = 7_u32 as f64 / 2.0;
    let checked = u16::try_from(300_i32);
    println!("{portion} and {average}");
    println!("Conversion Failed: {}", checked.is_err());

    println!("---------------------------");

    //operators
    let passengers = 17;
    let bus_capacity = 5;
    let full_buses = passengers / bus_capacity; //number of full buses
    let left_over = passengers % bus_capacity; // % is remainder
    let mut buses = full_buses;
    if left_over !=0{
        buses += 1;
    }
    println!("{buses} buses");

    println!("---------------------------");

    //Math methods abs, min, max, sqrt, powi
    let east_km = 3.9_f64;
    let north_km = 4.0_f64;
    let distance = (east_km.powi(2) + north_km.powi(2)).sqrt();
    let rounded_up = distance.ceil();
    println!("{distance} km round up to {rounded_up}");

    println!("---------------------------");

    //bools
    let has_pass = true;
    let gate_open = false;
    let is_staff = false;
    let can_enter = (has_pass || is_staff) && gate_open;
    println!("entry allowed: {can_enter}");

    println!("---------------------------");

    //if's
    let platform_changes = 2;
    let route_note = if platform_changes == 0 {
        "direct"
    } else if platform_changes == 1 {
        "one change"
    }else {
        "multiple changes"
    };
    println!("{route_note}");

    println!("---------------------------");

    //nested if
    let has_booking = true;
    let desk_open = false;
    if has_booking {
        if desk_open {
            println!("Collect your key");
        }else{
            println!("Wait for the desk to open");
        }
    } else {
        println!("Make a booking");
    }

    println!("---------------------------");

    //conditional in practice
    let urgent = false;
    let parcels = 12;
    let service = if urgent{
        "express"
    } else if parcels >= 10{
        "bulk"
    }else{
        "standard"
    };
    println!("{service}");


    println!("---------------------------");

    //match compares a value with patterns in order. Cover every possible input
    // '_' handles any value that reaches it, '|' is used for alts
    let day = 12;
    let service = match day{
        1..=5 => "weekday",
        6 | 7 => "weekend",
        _ => "invalid day",
    };
    println!("{service}");

    println!("---------------------------");

    //loops
    let mut checked = 0;
    let first_even_after_five = loop {
        checked += 1;
        if checked <= 5{
            continue; // skips the rest of the loop
        }
        if checked % 4 == 0{
            break checked; // returns the value after breaking
        }
    };
    println!("{first_even_after_five}");

    println!("---------------------------");

    //while loop
    let mut minutes_left = 3;
    while minutes_left > 0{
        println!("{minutes_left}");
        minutes_left -= 1;
    }
    println!("Depart");

    println!("---------------------------");

    //for loops
    let stops = ["Harbor", "Library", "Hill"];
    for (index, stop) in stops.iter().enumerate(){ //gets the iterations from enumerating the value in stops
        println!("{}: {stop}", index + 1); //calculation goes into the {}
    }
    for number in 1..=3 {
        println!("Car {number}");
    }

    println!("---------------------------");

    //nested loop, named 'break' exits a named outer loop while an unnamed 'break' exits the inner most one
    'rows: for row in 1..=3 {
        for seat in ['A', 'B', 'C']{
            if row == 2 && seat == 'B' {
                println!("Found {row}{seat}");
                break 'rows;
            }
        }
    }

    //loops in practice
    let daily_km = [3,4,2,4];
    let mut total_km = 0;
    for distance in daily_km {
        total_km += distance;
    }
    let mut passes = 0;
    while passes * 5 < total_km{
        passes += 1;
    }
    println!("{total_km} km needs {passes} passes");

    println!("---------------------------");

    //uses function 'fn'
    let total = trip_minutes(400, 8);
    println!("{total} minutes");

    println!("---------------------------");
    
    /*
    scope determines where a name is visible. a binding declared within a block is availible from its 
    declaration to the end of that block. A new binding can shadow an outer name. A block can return a value for use outside it    
    */
    let rate = 5;
    let evening_cost = {
        let rate = rate + 2;
        let hours = 3;
        rate * hours
    };
    println!("Base rate: {rate}; evening cost: {evening_cost}");

    println!("---------------------------");    

    //recursion
    println!("{}", sum_to(4));

    println!("---------------------------");

    //strings
    let mut route = String::from("East"); // 'string' owns a growable UTF-8 Buffer
    route.push_str(" Express");
    show(&route);
    show("Local");

    println!("---------------------------");

    //string methods
    let raw = "  cafe stop  ";
    let cleaned = raw.trim();
    let label = cleaned.replace("cafe", "caf\u{00e9}");
    println!("{} / {}", label.len(), label.chars().count());
    for part in label.split_whitespace(){
        println!("{part}");
    }

    println!("---------------------------");

    //ownership
    let original = String::from("Northbound");
    let moved = original;
    let duplicate = moved.clone();
    let coach = 7;
    let coach_copy = coach;
    println!("{moved} / {duplicate}");
    println!("{coach} / {coach_copy}");
    //println!("original: {original}"); fails because original has been replaced

    println!("---------------------------");

    //Borrowing and refrences
    let mut label2 = String::from("Express");
    let first_view = &label2;
    println!("{first_view}");
    add_zone(&mut label2);
    println!("{label2}");
    //println!("{first_view}"); Doesnt work because its an immutable borrow

    println!("---------------------------");

    //slices, borrow a contigous part of a collection, &[T] borrows elements and &str borrows text
    let fares = [140, 180, 220, 260];
    let middle: &[i32] = &fares[1..3];
    let label = "AB-620";
    let prefix = &label[..2];
    println!("{middle:?}, {prefix}");
    println!("{:?}", fares.get(3..6));

    println!("---------------------------");

    //data structures
    let seat_row = [true, false, true]; // fixed sequence
    let mut waitlist = vec!["Mina"]; // growable sequence
    waitlist.push("Homero");
    let passenger = ("Mina", 14_u32); // mixed types
    println!("{seat_row:?} / {waitlist:?} / {passenger:?}");

    println!("---------------------------");

    //Arrays
    let mut delays: [u32; 4] = [0; 4]; //creates an array from 0 -> 3
    delays[1] = 12;
    let total: u32 = delays.iter().sum();
    println!("{} entries , {total} minutes", delays.len());
    println!("{:?}", delays.get(4)); //returns none since its out of scope

    println!("---------------------------");

    //Vectors, growable sequences with push, pop, insert, remove
    let mut seats = vec![14, 18];
    seats.push(22); // appends to end
    seats.insert(1, 16); //inserts at index 1
    let removed = seats.remove(0); //removes 14 from index 0
    let last = seats.pop(); // removes from end
    println!("{seats:?}; removed {removed}; last {last:?}");

    println!("---------------------------"); 

    // Sorting Vectors
    let mut distances = vec![9, 2, 15, 2];
    distances.sort();
    println!("{distances:?}");
    println!("{:?}", distances.iter().position(|&km| km == 9));
    println!("{:?}", distances.iter().min());
    println!("Has 15:{}", distances.contains(&15));
    println!("Where is 15?:{:?}", distances.iter().position(|&meow| meow == 15));

    println!("---------------------------"); 

    // Vector Practice
    let readings = vec![11, 3, 14, 8];
    let mut warm = Vec::new();
    for &degrees in &readings {
        if degrees >= 10 {
            warm.push(degrees);
        }
    }
    println!("Warm: {warm:?}; max: {:?}", readings.iter().max());

    println!("---------------------------"); 

    //tuples have a fixed number of inputs with differing types, a one elemenet tuple needs a trailing comma like JSON
    let connection: (&str, u32, bool) = ("Green Line", 12, true);
    let (line, minutes, accessible) = connection;
    println!("{line}, {minutes} min, accessible: {accessible}");
    println!("Line again: {}", connection.0);

    println!("---------------------------"); 

    //Hash Map, associates each key with one value, insert, get, entry and remove
    use std::collections::HashMap;
    let mut visits = HashMap::new();
    for stop in ["Pier", "Park", "Pier"]{
        *visits.entry(stop).or_insert(0)+=1;
    }
    visits.insert("Museum", 10);

    println!("{:?}", visits.get("Pier"));
    println!("{:?}", visits.get("Museum"));

    println!("---------------------------"); 




}
