#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, log, symbol_short, Address, Env, String, Symbol, Vec,
};

// Structure to track collaboration details
#[contracttype]
#[derive(Clone)]
pub struct Collaboration {
    pub collab_id: u64,
    pub track_name: String,
    pub total_revenue: u64,
    pub is_active: bool,
}

// Structure to track collaborator shares
#[contracttype]
#[derive(Clone)]
pub struct Collaborator {
    pub artist: Address,
    pub collab_id: u64,
    pub share_percentage: u64, // in basis points (e.g., 2500 = 25%)
    pub earnings_withdrawn: u64,
}

// Mapping collab_id to Collaboration
#[contracttype]
pub enum CollabBook {
    Collab(u64),
}

// Mapping artist address and collab_id to Collaborator
#[contracttype]
pub enum ArtistBook {
    Artist(Address, u64),
}

// Counter for collaboration IDs
const COLLAB_COUNTER: Symbol = symbol_short!("COL_CNT");

#[contract]
pub struct MusicCollabContract;

#[contractimpl]
impl MusicCollabContract {
    // Function to create a new music collaboration
    pub fn create_collaboration(
        env: Env,
        track_name: String,
        artists: Vec<Address>,
        share_percentages: Vec<u64>,
    ) -> u64 {
        // Validate that artists and shares have same length
        if artists.len() != share_percentages.len() {
            log!(&env, "Artists and share percentages length mismatch");
            panic!("Artists and share percentages must have same length");
        }

        // Validate that shares add up to 10000 (100%)
        let mut total_share: u64 = 0;
        for i in 0..share_percentages.len() {
            total_share += share_percentages.get(i).unwrap();
        }
        if total_share != 10000 {
            log!(&env, "Total shares must equal 10000 (100%)");
            panic!("Total shares must equal 10000");
        }

        let mut collab_count: u64 = env.storage().instance().get(&COLLAB_COUNTER).unwrap_or(0);
        collab_count += 1;

        // Create the collaboration
        let new_collab = Collaboration {
            collab_id: collab_count,
            track_name: track_name.clone(),
            total_revenue: 0,
            is_active: true,
        };

        env.storage()
            .instance()
            .set(&CollabBook::Collab(collab_count), &new_collab);
        env.storage().instance().set(&COLLAB_COUNTER, &collab_count);

        // Register all collaborators with their shares
        for i in 0..artists.len() {
            let artist = artists.get(i).unwrap();
            let share = share_percentages.get(i).unwrap();

            let collaborator = Collaborator {
                artist: artist.clone(),
                collab_id: collab_count,
                share_percentage: share,
                earnings_withdrawn: 0,
            };

            env.storage().instance().set(
                &ArtistBook::Artist(artist.clone(), collab_count),
                &collaborator,
            );
        }

        env.storage().instance().extend_ttl(5000, 5000);
        log!(&env, "Collaboration created with ID: {}", collab_count);
        collab_count
    }

    // Function to add revenue to a collaboration
    pub fn add_revenue(env: Env, collab_id: u64, revenue_amount: u64) {
        let mut collab = Self::view_collaboration(env.clone(), collab_id);

        if !collab.is_active {
            log!(&env, "Collaboration is not active");
            panic!("Collaboration is not active");
        }

        collab.total_revenue += revenue_amount;
        env.storage()
            .instance()
            .set(&CollabBook::Collab(collab_id), &collab);
        env.storage().instance().extend_ttl(5000, 5000);

        log!(
            &env,
            "Revenue of {} added to Collaboration ID: {}",
            revenue_amount,
            collab_id
        );
    }

    // Function to withdraw earnings based on share percentage
    pub fn withdraw_earnings(env: Env, artist: Address, collab_id: u64) -> u64 {
        artist.require_auth();

        let collab = Self::view_collaboration(env.clone(), collab_id);
        let mut collaborator = Self::view_collaborator(env.clone(), artist.clone(), collab_id);

        if collaborator.share_percentage == 0 {
            log!(&env, "Artist not part of this collaboration");
            panic!("Artist not part of this collaboration");
        }

        // Calculate total earnings based on share percentage
        let total_earnings = (collab.total_revenue * collaborator.share_percentage) / 10000;
        let available_earnings = total_earnings - collaborator.earnings_withdrawn;

        if available_earnings == 0 {
            log!(&env, "No earnings available to withdraw");
            panic!("No earnings available to withdraw");
        }

        collaborator.earnings_withdrawn += available_earnings;
        env.storage().instance().set(
            &ArtistBook::Artist(artist.clone(), collab_id),
            &collaborator,
        );
        env.storage().instance().extend_ttl(5000, 5000);

        log!(
            &env,
            "Artist withdrew {} from Collaboration ID: {}",
            available_earnings,
            collab_id
        );
        available_earnings
    }

    // Function to view collaboration details
    pub fn view_collaboration(env: Env, collab_id: u64) -> Collaboration {
        env.storage()
            .instance()
            .get(&CollabBook::Collab(collab_id))
            .unwrap_or(Collaboration {
                collab_id: 0,
                track_name: String::from_str(&env, "Not_Found"),
                total_revenue: 0,
                is_active: false,
            })
    }

    // Function to view collaborator details
    pub fn view_collaborator(env: Env, artist: Address, collab_id: u64) -> Collaborator {
        env.storage()
            .instance()
            .get(&ArtistBook::Artist(artist.clone(), collab_id))
            .unwrap_or(Collaborator {
                artist: artist.clone(),
                collab_id: 0,
                share_percentage: 0,
                earnings_withdrawn: 0,
            })
    }
}
