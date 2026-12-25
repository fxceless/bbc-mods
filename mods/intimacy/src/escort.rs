//! Female-Side VISF Stripper Pole Dancing, Street Twerking & Street Escort Solicitation Loop.
//!
//! Works for **Lucia** (`LUCIA_MODEL_KEY`) and all Character-Swapped playable female cast members
//! (**Mandy**, **Vicki**, etc. — detected natively on Lucia's ped via `undress::detect_swapped_female_profile`).
//!
//! ## Features
//! 1. **Apartment & Club Stripper Pole Dancing (100% Real native in-game Clips):**
//!    - Detects the real stripper pole in the 50% save apartment (`nm16_apt1b_lounge_pole_tidy`,
//!      `key64 = 0x3224_D252_8650_0794` inside `nm16_apt_1_gfa_bespoke`) plus real strip-club stage
//!      poles via `CObjectPool` / `CBuildingPool` + `WorldProbe` floor snap.
//!    - Shows native bottom-right `CUiPrompt` `[Y / E] Dance on Pole` and streams/plays the game's real
//!      `joh@pole_dancer`, `delights@single_pole_dancer`, `delights@pole_dancer@counterclockwise`, and
//!      `ambient@scenarios@prop@stripperpole` animations via `TASK::TASK_SCRIPTED_ANIMATION` (`0x044F_2930`).
//!    - In-dance native `CUiPrompt` controls: `[Y/E] Next Pole Move`, `[X/G] Strip / Restore Outfit`,
//!      `[B] Stop Dancing` (KB+M & Controller).
//! 2. **Twerk Anywhere (On Foot):**
//!    - Toggle anytime on foot as Lucia/Mandy/Vicki via **`T`** (KB) or **`LB + D-Pad Down`** (Controller).
//!    - Streams/plays the game's real `scripted@non_interactive_events@ped_twerk@showoff_twerk` (standing &
//!      hands-on-ground twerk loops) and `ambient@scenarios@stand@dance@twerk@female_a/b` clips.
//! 3. **Street Solicitation -> Client Pulls Up -> Drives & Parks -> VISF Car Sex -> Real Cash Payout:**
//!    - On the street a menu asks who to attract (`ClientSource`); indoors only men from the same interior come.
//!    - Looking for clients enters native mission state (`uiObjectivesDataProvider` bottom-center
//!      objective bar + `CBlipManager` blip + `MAP::SET_BLIP_ROUTE` GPS).
//!    - Attracts a real passing male NPC driver (`CVehiclePool` + `CSeatManager::GetPedInSeat` + `is_ped_male_human`, alone in a moving car),
//!      tasks him to pull over (`TASK_VEHICLE_DRIVE_TO_COORD` `0x05C3_A530`) and stay put (`TASK_VEHICLE_PARK` `0x044D_8670`).
//!    - Men on foot walk up to her instead, and after the deal follow her to a spot of her choice.
//!    - Native `CUiPrompt` `[X/G] Negotiate with Client` (while focusing his car; `[Y/E]` if he is on foot) opens the game's native `FeedsRoot.ModalDialogFeed`
//!      choice dialog (`$200` Keep Outfit / `$350` Naked / Wave Off).
//!    - Lucia boards the front passenger seat (`TASK_ENTER_VEHICLE` seat `0`), client drives to a quiet
//!      secluded spot & parks (or pulls over early anytime via `[X/G] Tell Client to Park Here`, or Lucia
//!      can take the wheel herself), VISF launches its native `car_front` / `car_rear` car sex scene with
//!      skin-tone-matched male genitals + VI CBBE + breast/butt jiggle, and on exit credits real persisted
//!      Green Wallet cash (`CInventory::AddItemAutoResolve` `0x02EC_47E0` + `HUD_REFRESH_ALL_CASH`).

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use crate::furniture::{self, FurnitureTarget};
use crate::furniture_catalog::FurnitureKind;
use crate::math::{Vec3, joaat32};
use crate::native_ui::{ClientSource, KitchenChoice};
use crate::pack::StripLevel;
use crate::rva::{
    ANIM_FLAG_EXTRACT_INITIAL_OFFSET, ANIM_FLAG_LOOPING, ANIM_FLAG_NOT_INTERRUPTABLE,
    ANIM_FLAG_OVERRIDE_PHYSICS, ANIM_FLAG_USE_KINEMATIC_PHYSICS, DEFAULT_NAVMESH_FINAL_HEADING,
    DRIVING_MODE_TAXI, LiveCashSnapshot, PinnedPedModelReq,
    TASK_ID_ENTER_VEHICLE, TASK_ID_SCRIPTED_ANIM,
    TASK_ID_VEHICLE_DRIVE_TO_COORD, WORLD_PROBE_FLAGS_MAP, WORLD_PROBE_FLAGS_MAP_AND_PROPS,
    add_native_blip_modifier_locked, add_player_cash_locked, clear_native_blip_route_locked,
    clear_native_objective_text, clear_ped_tasks_immediately_real_locked,
    clear_ped_tasks_primary_locked, clear_ped_tasks_real_locked, clip_initial_mover_pos_locked,
    configure_escort_client_ped_locked,
    create_native_blip_at_coords_locked, default_model_look, does_anim_dict_exist_locked,
    entity_basis_and_pos, entity_bone_world_pos, entity_is_visible, entity_model_key64_and_aabb,
    entity_handle, entity_world_pos, entity_yaw, find_model_look_by_outfit, find_vehicle_front_occupants,
    for_each_live_building, for_each_live_object, for_each_live_ped, for_each_live_vehicle,
    gameplay_cam_frame, get_anim_clip_locked, get_interior_at_coords, get_ped_in_vehicle_seat,
    get_script_task_status_locked, has_anim_dict_loaded_locked, has_current_script_handler_locked,
    has_look_loaded, is_first_person_view_active, is_lucia_ped, is_ped_dead_or_dying,
    is_cellphone_active, is_ped_in_group_of_locked, is_ped_live, is_ped_male_human, is_ped_task_active,
    is_script_task_active_locked, is_vehicle_live, local_player_ped, ped_current_vehicle,
    ped_gender_debug, play_text_alert_sound, probe_world_ray, refresh_native_hud_cash_locked,
    remove_native_blip_locked, remove_ped_from_group_locked, request_anim_dict_locked,
    script_cam_configure_locked, script_cam_create_locked, script_cam_destroy_locked,
    script_cam_exists_locked, script_cam_render_locked, script_cam_set_active_locked,
    set_entity_coords_locked,
    set_group_formation_locked, set_group_separation_range_locked, set_native_blip_coords_locked,
    set_native_blip_route_locked, set_native_gps_blip_locked, set_native_objective_text,
    set_ped_as_group_member_locked, set_ped_blocking_non_temp_events_locked, set_ped_config_flag_locked, set_ped_into_vehicle_locked,
    set_ped_never_leaves_group_locked, set_ped_passenger_opt_locked, set_ped_relationship_group_hash_locked,
    set_vehicle_exclusive_driver_locked, set_vehicle_individual_door_lock_locked,
    set_vehicle_lock_flag_locked, snapshot_player_cash_locked, spawn_world_ped_stock_locked,
    stop_anim_task_locked, task_enter_vehicle_locked, task_follow_nav_mesh_to_coord_locked,
    task_leave_vehicle_locked, task_scripted_anim_at_origin_locked, task_scripted_anim_locked,
    task_vehicle_drive_to_coord_taxi_locked,
    task_vehicle_drive_wander_locked, task_vehicle_park_locked, task_wander_standard_locked,
    unlock_vehicle_doors_locked, vehicle_door_lock_state, vehicle_num_seats,
};
use crate::undress::{self, MaleNudeProfile};

// ============================================================================
// Constants & Verified Native Catalogs
// ============================================================================

const RATE_KEEP_OUTFIT_USD: u32 = 200;
const RATE_NAKED_USD: u32 = 350;

/// Verified native in-game companion blip style, sprite & GPS modifier hashes
/// (identical to `bootycall.rs` & `mod-burglary/src/burglary.rs`, live-verified on radar + map).
const BLIP_STYLE_OBJECTIVE: u32 = 0x1857_A152;
const BLIP_MODIFIER_GPS_WAYPOINT: u32 = 0x17A6_64B2;

/// Verified adult male street client archetypes (reused from live-verified `pester.rs` male cast,
/// spawned via `bootycall.rs`'s `POPTYPE_MISSION` pipeline so clients never despawn mid-encounter).
#[derive(Clone, Copy)]
struct StreetClientArchetype {
    name: &'static str,
    model_key: u64,
    outfit_id: u32,
    nude_profile: MaleNudeProfile,
}

const STREET_CLIENT_ROSTER: &[StreetClientArchetype] = &[
    StreetClientArchetype {
        name: "Mateo",
        model_key: 0x7138_15A9_15DB_4A0A,
        outfit_id: 0x78E3_6BA3,
        nude_profile: MaleNudeProfile::tan_latino(),
    },
    StreetClientArchetype {
        name: "Devon",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: 0x1F9D_7095,
        nude_profile: MaleNudeProfile::deep_brown(),
    },
    StreetClientArchetype {
        name: "Luke",
        model_key: 0x6711_F5AB_D530_E273,
        outfit_id: 0xF5A1_57D8,
        nude_profile: MaleNudeProfile::caucasian(),
    },
    StreetClientArchetype {
        name: "Rafa",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: 0xA2A7_F6AC,
        nude_profile: MaleNudeProfile::tan_latino(),
    },
    StreetClientArchetype {
        name: "Nico",
        model_key: 0x91D8_F38C_8213_4E06,
        outfit_id: 0xA3C1_5B42,
        nude_profile: MaleNudeProfile::caucasian(),
    },
    StreetClientArchetype {
        name: "Tariq",
        model_key: 0x4554_DD75_44D4_916D,
        outfit_id: 0x7C45_A9E8,
        nude_profile: MaleNudeProfile::tan_latino(),
    },
];

/// Ped world Z offset above physical floor (`SKEL_L_Toe0 ~ -0.966 m`).
const PED_STANDING_HALF_HEIGHT: f32 = 0.965;
/// Distance from the true pole cylinder axis where Lucia anchors while dancing (`0.0m`:
/// Native pole clips orbit around the local `(0, 0)` pole axis; collision is disabled + root
/// frozen at `tid == 0` so Havok cannot push her off the solid `CBuilding` pole).
const POLE_EXIT_STANDOFF_M: f32 = 0.72;
/// Maximum distance from a stripper pole to show `[Y / E] Dance on Pole`.
const POLE_PROMPT_MAX_DIST_M: f32 = 1.95;

/// Verified 64-bit `mm3_64` archetype keys for the composite apartment lounge+pole props (`levels.rpf`).
const APT_LOUNGE_POLE_TIDY_KEY: u64 = 0x3224_D252_8650_0794;
const APT_LOUNGE_POLE_KEY: u64 = 0x3A92_0115_7BB4_83B5;

/// Verified 64-bit `mm3_64` archetype keys for real the Xbox title stripper poles (`levels.rpf`).
const STRIPPER_POLE_KEYS: &[u64] = &[
    0x3224_D252_8650_0794, // nm16_apt1b_lounge_pole_tidy (50% save Crosstown Story Apartment!)
    0x3A92_0115_7BB4_83B5, // nm16_apt1b_lounge_pole
    0xCCDB_E5B7_CA57_D115, // prop_am_stripper_pole_01a
    0x643F_6283_3B9F_C25D, // prop_am_strip_pole_01a
    0xDADD_9F56_1770_556B, // prop_strip_pole_01
];

/// Verified native in-game animation move definition (`dict_name` + `clip_name` from `anim.rpf` / `story000.rpf`).
#[derive(Clone, Copy)]
struct NativeDanceMove {
    label: &'static str,
    dict: &'static str,
    /// Optional pre-resolved 32-bit `fwAnimManager` dictionary hash (`0` = compute `joaat32(dict)`).
    dict_hash_override: u32,
    clip: &'static str,
    looping: bool,
    /// Optional pole cylinder base `(x, y, floor_z)` in this clip's authored scene space when the
    /// scene origin is offset from the pole (e.g. `scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction`
    /// in Crosstown Story Apartment `nm16_apt_1_gfa_bespoke`, where `S_world = (-468.140, 1237.740, 8.850)`
    /// at `0°` yaw and the pole base sits at `(-469.003, 1240.586, 7.097)` -> `(-0.863, +2.846, -1.753)`).
    /// When `Some([px, py, pz])`, `compute_native_pole_origin` places `origin_pos = pole_pos - R(scene_yaw) * P_local`
    /// with `ANIM_FLAG_EXTRACT_INITIAL_OFFSET` so the authored pole maps dead-center onto any pole in the world.
    scene_pole_local: Option<[f32; 3]>,
    /// Measured local `(right, fwd)` coordinates in Lucia's frame where this clip's gripping
    /// hand(s) hold the virtual pole; used only when a clip lacks a pole-local authored mover.
    grip_right: f32,
    grip_fwd: f32,
    /// Measured vertical Z offset applied on top of `floor_z + PED_STANDING_HALF_HEIGHT` on frame 0
    /// so each clip lands flush on the stage deck without mid-air spawning.
    base_z_offset: f32,
}

impl NativeDanceMove {
    #[inline]
    fn resolved_dict_hash(self) -> u32 {
        if self.dict_hash_override != 0 {
            self.dict_hash_override
        } else {
            joaat32(self.dict)
        }
    }
}

/// Real native stripper pole dance, Lucia's own apartment pole practice, and Jack of Hearts VIP
/// spinning moves verified in `anim.rpf` & `story000.rpf`. Dispatched natively via
/// `TASK::TASK_SCRIPTED_ANIMATION` (`0x044F_2930`) with world scene origin (`initial_pos` +
/// `initial_rot` in degrees) + kinematic physics + `AF_EXTRACT_INITIAL_OFFSET`.
/// Non-looping spin clips automatically advance to the next looping pose on completion.
const POLE_MOVES: &[NativeDanceMove] = &[
    NativeDanceMove {
        label: "Pole Pose B (High)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip: "b_high_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.36,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Lucia Pole Practice",
        dict: "scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction",
        dict_hash_override: 0,
        clip: "pole_dance_practice_lucia",
        looping: true,
        // Verified to 1mm in `story000.rpf sub=371 #24` (`0x3059_5318`) + `nm16_apt_1_gfa_bespoke`:
        // scene origin `S = (-468.140, 1237.740, 8.850)` @ 0deg; pole base `(-469.003, 1240.586, 7.097)`.
        scene_pole_local: Some([-0.863, 2.846, -1.753]),
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin CW (Low)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_a",
        dict_hash_override: 0,
        clip: "low_a_pole_main_trans_low_b_pole_cw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Pose B (Low)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip: "b_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.01,
        grip_fwd: 0.33,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin CCW (Low)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_b",
        dict_hash_override: 0,
        clip: "low_b_pole_main_trans_low_d_pole_ccw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Pose A (Low)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip: "a_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.05,
        grip_fwd: -0.06,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin 180 (Low)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_a",
        dict_hash_override: 0,
        clip: "low_a_pole_main_trans_low_b_pole_180_long_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Delights Pole Spin",
        dict: "scripted@non_interactive_events@club@delights@pole_dancer@counterclockwise",
        dict_hash_override: 0,
        clip: "cc_idle_00_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: -0.09,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin CW (High)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@high_c",
        dict_hash_override: 0,
        clip: "high_c_pole_main_trans_high_b_pole_cw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Pose C (Low)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_c_and_d",
        dict_hash_override: 0,
        clip: "c_low_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.21,
        grip_fwd: -0.10,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Spin CW (Low D)",
        dict: "scripted@businesses@strip_club@joh@club_joh_vip_pole_dancer@low_d",
        dict_hash_override: 0,
        clip: "low_d_pole_main_trans_low_a_pole_cw_ped_00",
        looping: false,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.35,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Twerk (Front)",
        dict: "ambient@scenarios@prop@stripperpole@front@dance@twerk@dancer@female_a@average@base",
        dict_hash_override: 0,
        clip: "base",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.00,
        grip_fwd: 0.38,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Pole Pose A (High)",
        dict: "scripted@businesses@strip_club@joh@pole_dancer@pose_a_and_b",
        dict_hash_override: 0,
        clip: "a_high_base_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.21,
        grip_fwd: -0.07,
        base_z_offset: 0.0,
    },
];

/// Real native street / free-roam standing & floor twerk moves verified in `anim.rpf`.
const TWERK_MOVES: &[NativeDanceMove] = &[
    NativeDanceMove {
        label: "Standing Twerk",
        dict: "scripted@non_interactive_events@ped_twerk@showoff_twerk",
        dict_hash_override: 0,
        clip: "1f_standing_loop_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Hands-on-Ground Twerk",
        dict: "scripted@non_interactive_events@ped_twerk@showoff_twerk",
        dict_hash_override: 0,
        clip: "1f_hands_on_ground_loop_ped_00",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Street Twerk (Style A)",
        dict: "ambient@scenarios@stand@dance@twerk@female_a@average@base",
        dict_hash_override: 0,
        clip: "base",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
    },
    NativeDanceMove {
        label: "Street Twerk (Style B)",
        dict: "ambient@scenarios@stand@dance@twerk@female_b@average@base",
        dict_hash_override: 0,
        clip: "base",
        looping: true,
        scene_pole_local: None,
        grip_right: 0.0,
        grip_fwd: 0.0,
        base_z_offset: 0.0,
    },
];

/// Peds rarely stream in past ~200 m, so a crowd count beyond that would read as empty.
const SPOT_DISTANCE_M: std::ops::RangeInclusive<f32> = 100.0..=200.0;
const SPOT_CROWD_RADIUS_M: f32 = 45.0;
/// A new spot must be at least this far from the one the client got stuck on the way to.
const SPOT_REJECT_RADIUS_M: f32 = 60.0;
const SPOT_LABEL: &str = "Quiet Spot";

/// How many people nearby a car parked on the street counts as, next to one in a parking lot or an alley.
const STREET_PARKING_PENALTY: usize = 6;
/// Sideways distance between cars parked side by side. Along a street they stand one behind the other.
const PARKING_ROW_GAP_M: std::ops::RangeInclusive<f32> = 2.2..=4.5;
const PARKING_ROW_OFFSET_M: f32 = 1.5;
const ALLEY_WALL_DISTANCE_M: f32 = 6.0;
const ALLEY_PROBE_HEIGHT_M: f32 = 1.0;

const SPOT_ARRIVAL_M: f32 = 8.0;
/// Close enough when the car stops or starts driving away again: parked cars can be off the road.
const SPOT_NEARBY_M: f32 = 35.0;
const SPOT_DRIVING_AWAY_M: f32 = 10.0;
/// Longer than a red light.
const RIDE_STUCK_MS: u64 = 20_000;
const RIDE_PROGRESS_M: f32 = 6.0;
const PARK_SETTLE_LIMIT_MS: u64 = 12_000;

const TRAFFIC_SCAN_INTERVAL_MS: u64 = 600;
/// Slower cars are parked or manoeuvring in a lot, where the driver ignores orders to come over.
const PASSING_CAR_MIN_SPEED_MPS: f32 = 3.0;
const MAX_DRIVE_REFUSALS: u8 = 3;
const CLIENT_SCAN_RANGE_M: std::ops::RangeInclusive<f32> = 15.0..=80.0;
/// How far to the side of a passing car Lucia may be for its driver to be a client.
const CLIENT_SIDE_RANGE_M: f32 = 30.0;
const CLIENT_BRAKING_MPS2: f32 = 4.0;
const APPROACH_SPEED_MPS: f32 = 8.0;
const PULL_OVER_SPEED_MPS: f32 = 5.0;

const PULL_OVER_DISTANCE_M: f32 = 20.0;
const PULL_OVER_ARRIVAL_M: f32 = 4.0;
/// Getting this much further away than before means he drove past the spot.
const PULL_OVER_MISSED_M: f32 = 6.0;
const PULL_OVER_LIMIT_MS: u64 = 15_000;
/// How far ahead of the car to look for a free stretch of curb.
const PULL_OVER_AHEAD_M: [f32; 4] = [10.0, 14.0, 18.0, 22.0];
/// Without a curb, this still clears most of the lane.
const PULL_OVER_DEFAULT_SHIFT_M: f32 = 2.0;
/// Room a stopped car needs from the center of another one.
const PULL_OVER_CLEARANCE_AHEAD_M: f32 = 6.0;
const PULL_OVER_CLEARANCE_SIDE_M: f32 = 2.0;
const PULL_OVER_PLAYER_CLEARANCE_M: f32 = 4.0;
const CURB_PROBE_STEP_M: f32 = 0.5;
const CURB_PROBE_COUNT: usize = 17;
const CURB_HEIGHT_M: std::ops::RangeInclusive<f32> = 0.06..=0.35;
/// Half a car plus a small gap.
const CAR_CENTER_TO_CURB_M: f32 = 1.3;
/// Parking type of `TASK_VEHICLE_PARK` that stops the car at the given place.
const PARK_IN_PLACE: i32 = 1;

const PEDESTRIAN_SCAN_RANGE_M: std::ops::RangeInclusive<f32> = 0.0..=25.0;
const PEDESTRIAN_SCAN_HEIGHT_M: f32 = 3.0;
const WALK_UP_LIMIT_MS: u64 = 32_000;
const WALK_UP_LOST_DISTANCE_M: f32 = 40.0;
/// How long a dismissed driver waits for Lucia to get out of his car.
const PLAYER_EXIT_LIMIT_MS: u64 = 10_000;
/// A man on foot gives up when Lucia walks away from him or ignores him.
const WALK_UP_WAIT_DISTANCE_M: f32 = 20.0;
const WALK_UP_WAIT_LIMIT_MS: u64 = 30_000;

const CLIENT_TALK_DISTANCE_M: f32 = 4.8;
const CLIENT_WAIT_DISTANCE_M: f32 = 80.0;
const CLIENT_WAIT_LIMIT_MS: u64 = 90_000;

// ============================================================================
// State Machine Types
// ============================================================================

#[derive(Clone, Copy, Debug)]
struct StripperPoleTarget {
    entity: usize,
    key64: u64,
    is_building: bool,
    /// True world OBB center of the metal pole cylinder (`raw_pos + right*mid.x + fwd*mid.y + up*mid.z`).
    world_pos: Vec3,
    /// Raw entity matrix pivot before local AABB midpoint transform (logged for diagnostics).
    raw_pos: Vec3,
    bb_min: Vec3,
    bb_max: Vec3,
    floor_z: f32,
    dist_2d: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum DanceMode {
    None,
    Pole {
        pole_pos: Vec3,
        floor_z: f32,
        stand_pos: Vec3,
        stand_yaw: f32,
        nudge_pos: Vec3,
        nudge_yaw: f32,
        exit_pos: Vec3,
        exit_yaw: f32,
        locked_ped: usize,
        started_ms: u64,
    },
    StreetTwerk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SoloOutfitStage {
    Clothed,
    TopOff,
    FullNude,
}

struct TwerkNotice {
    min_delay_ms: u64,
    chance_pct: u32,
    parked_delay_ms: u64,
}

impl SoloOutfitStage {
    fn twerk_notice(self) -> TwerkNotice {
        match self {
            Self::Clothed => TwerkNotice { min_delay_ms: 6_500, chance_pct: 12, parked_delay_ms: 18_000 },
            Self::TopOff => TwerkNotice { min_delay_ms: 4_000, chance_pct: 28, parked_delay_ms: 12_000 },
            Self::FullNude => TwerkNotice { min_delay_ms: 2_000, chance_pct: 45, parked_delay_ms: 8_000 },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TrafficScan {
    PassingOnly,
    PassingThenParked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SolicitPhase {
    Idle,
    /// Lucia started dancing on the street and the player is choosing who to attract.
    ChoosingClientSource,
    /// Lucia is twerking; looking for clients of the chosen `ClientSource`.
    Soliciting,
    /// Streaming & spawning a persistent `POPTYPE_MISSION` male companion client into a nearby car.
    SpawningClient,
    /// A driver noticed her and is on his way (with live companion map blip).
    ClientApproaching,
    /// Client is stopping at the side of the road near Lucia.
    PullingOver,
    /// A man on foot is walking over to Lucia.
    ClientWalkingToPlayer,
    /// Client waits in his parked car, or next to Lucia if he is on foot, for her to negotiate.
    ClientWaiting,
    /// native in-game choice modal is open for rate/service selection.
    Negotiating,
    /// Deal accepted: client waits at the wheel until Lucia hops in the passenger seat.
    FollowToCar,
    /// Both in car; client is driving to a secluded spot (or player took the wheel).
    DrivingToSpot,
    /// Arrived at secluded spot (or player hit "Park Here"); waiting for car to settle.
    Parking,
    /// Parked at the secluded spot! Player can start inside the car (Front Seat / Backseat / Truck Bed)
    /// OR walk out of the car so the client follows on foot (`CPedGroup`) for Car Hood/Trunk/Side, Wall,
    /// or open Public/Street scenes — all crediting the agreed payout on completion!
    AtSecludedSpot,
    /// VISF escort scene (car, hood, wall, or public) is actively running.
    InScene,
    /// Scene finished; cash credited, waiting for outfit restore before client drives off.
    PayoutAndDismiss,
}

#[derive(Clone, Copy, Debug)]
struct AnimRequest {
    dict_hash: u32,
    clip_hash: u32,
    label: &'static str,
    dict_name: &'static str,
    clip_name: &'static str,
    looping: bool,
    requested_ms: u64,
    dispatched_ms: u64,
    dict_requested: bool,
    dict_loaded: bool,
    dispatched: bool,
    attempts_remaining: usize,
}

#[derive(Clone, Copy, Debug)]
struct PendingEscortCashVerify {
    before: LiveCashSnapshot,
    added_usd: u32,
    op_id: u32,
    verify_at_ms: u64,
}

/// Progress of a client-driven ride. Counts only time spent in game, so pausing never ends a ride.
#[derive(Clone, Copy, Debug)]
struct RideProgress {
    spot: Vec3,
    closest_m: f32,
    limit_ms: u64,
    elapsed_ms: u64,
    stalled_ms: u64,
    last_progress_pos: Vec3,
    last_update_ms: u64,
}

impl RideProgress {
    const IDLE: Self = Self {
        spot: Vec3::ZERO,
        closest_m: f32::MAX,
        limit_ms: 0,
        elapsed_ms: 0,
        stalled_ms: 0,
        last_progress_pos: Vec3::ZERO,
        last_update_ms: 0,
    };

    fn start(spot: Vec3, car_pos: Vec3, now_ms: u64) -> Self {
        let distance = car_pos.dist_2d(spot);
        Self {
            spot,
            closest_m: distance,
            limit_ms: 45_000 + (distance * 400.0) as u64,
            last_progress_pos: car_pos,
            last_update_ms: now_ms,
            ..Self::IDLE
        }
    }

    fn update(&mut self, car_pos: Vec3, now_ms: u64) {
        let step_ms = now_ms.saturating_sub(self.last_update_ms).min(500);
        self.last_update_ms = now_ms;
        self.elapsed_ms += step_ms;
        self.closest_m = self.closest_m.min(car_pos.dist_2d(self.spot));
        if car_pos.dist_2d(self.last_progress_pos) > RIDE_PROGRESS_M {
            self.last_progress_pos = car_pos;
            self.stalled_ms = 0;
        } else {
            self.stalled_ms += step_ms;
        }
    }

    fn has_arrived(&self, car_pos: Vec3, car_stopped: bool) -> bool {
        let distance = car_pos.dist_2d(self.spot);
        let driving_away = distance > self.closest_m + SPOT_DRIVING_AWAY_M;
        distance <= SPOT_ARRIVAL_M || (self.closest_m <= SPOT_NEARBY_M && (car_stopped || driving_away))
    }

    fn is_stuck(&self) -> bool {
        self.stalled_ms >= RIDE_STUCK_MS
    }

    fn is_overdue(&self) -> bool {
        self.elapsed_ms >= self.limit_ms
    }
}

struct EscortState {
    // Pole detection
    nearby_pole: Option<StripperPoleTarget>,
    snapped_stage_poles: Vec<(Vec3, f32, f32)>,
    last_pole_scan_ms: u64,
    last_logged_pole_sig: (usize, u64),

    // Active solo dance (pole or street twerk)
    dance_mode: DanceMode,
    move_idx: usize,
    anim_req: Option<AnimRequest>,
    active_anim: Option<(u32, u32)>,
    pending_stop_anim: Option<(u32, u32)>,
    pending_pole_exit: Option<(Vec3, Vec3, f32)>,
    pending_pole_renudge_at_ms: u64,
    pole_ground_next_ms: u64,
    pole_ground_samples_left: u8,
    pole_cam_id: i32,
    pole_cam_rendering: bool,
    pole_cam_initialized: bool,
    pole_cam_yaw: f32,
    pole_cam_pitch: f32,
    pole_cam_dist: f32,
    pole_cam_fov: f32,
    pole_cam_smooth_focus: Vec3,
    pole_cam_smooth_dist: f32,
    pole_cam_ceiling_z: f32,
    pole_cam_wall_dist: f32,
    pole_cam_last_probe_ms: u64,
    pole_cam_delta_yaw: f32,
    pole_cam_delta_pitch: f32,
    pole_cam_delta_dist: f32,
    solo_outfit: SoloOutfitStage,
    pending_clear_player_tasks: bool,
    pending_clear_force_idle: bool,

    // Street solicitation & client car-sex loop
    solicit: SolicitPhase,
    client_ped: usize,
    /// `0` for a client on foot.
    client_veh: usize,
    client_configured: bool,
    client_exited_car_cmd_sent: bool,
    taxi_ride_flags_applied: bool,
    driver_door_locked: bool,
    client_enter_task_active: bool,
    player_enter_task_active: bool,
    pending_clear_player_ride_flags: bool,
    pending_player_board_car: bool,
    client_entered_phase_ms: u64,
    last_traffic_scan_ms: u64,
    notice_roll_counter: u64,
    last_scan_log_ms: u64,
    last_drive_cmd_ms: u64,
    // Persistent companion client spawner (`bootycall.rs` `POPTYPE_MISSION` pipeline)
    spawn_roster_idx: usize,
    spawn_target_veh: usize,
    spawn_model_req: Option<Box<PinnedPedModelReq>>,
    spawn_look_checked: bool,
    spawn_look12: Option<[u8; 12]>,
    spawn_look_wait_ms: u64,
    pending_release_model_req: bool,
    pullup_pos: Vec3,
    pull_over_closest_m: f32,
    drive_refusals: u8,
    /// Cars in range at the last traffic scan, to tell which ones are moving.
    scanned_cars: Vec<(usize, Vec3)>,
    last_running_tick_ms: u64,
    ride: RideProgress,
    rejected_spot: Option<Vec3>,
    spot_kind: SpotKind,
    /// The client is still on his way to the curb before he parks.
    pulling_over_to_park: bool,
    client_car_hold: Option<(Vec3, f32)>,
    client_was_spawned: bool,
    client_source: ClientSource,
    agreed_rate_usd: u32,
    agreed_naked: bool,
    park_early_requested: bool,
    car_still_since_ms: u64,
    both_seated_since_ms: u64,
    player_out_of_car_since_ms: u64,
    last_car_pos: Vec3,
    last_car_check_ms: u64,
    spot_walked_out: bool,
    spot_primary_target: Option<FurnitureTarget>,
    spot_secondary_target: Option<FurnitureTarget>,
    last_group_check_ms: u64,
    pending_launch_scene: Option<Option<FurnitureTarget>>,
    pending_payout_usd: u32,
    pending_cash_verify: Option<PendingEscortCashVerify>,
    pending_dismiss_client: Option<(usize, usize)>,
    client_original_relationship: Option<u32>,
    player_exit_deadline_ms: u64,
    player_exit_requested: bool,
    declined_vehs: Vec<(usize, u64)>,
    ambient: crate::ambient::Schedule,
    ambient_declined_peds: crate::flirt::CooldownList,
    pending_walk_up: Option<crate::ambient::Candidate>,
    walk_up_handle: Option<u32>,
    walk_up_launch_ready: bool,
    /// He came because she was dancing, not as an opt-in ambient offer.
    walk_up_attracted_by_dance: bool,

    // Native HUD & blips
    blip_handle: i32,
    blip_wants_route: bool,
    desired_blip_pos: Option<(Vec3, &'static str, bool)>,
    last_blip_update_ms: u64,
    desired_objective: Option<String>,
    last_objective_sent: String,
    last_objective_ms: u64,

    // Desired native CUiPrompt labels (`slot[6..9]`)
    prompt_primary: Option<&'static str>,
    prompt_secondary: Option<&'static str>,
    prompt_cancel: Option<&'static str>,
    prompts_dirty: bool,
    was_club_owned: bool,
}

impl EscortState {
    fn start_soliciting(&mut self, now: u64) {
        self.solicit = SolicitPhase::Soliciting;
        self.client_entered_phase_ms = now;
        self.last_traffic_scan_ms = now;
        self.scanned_cars.clear();
    }

    fn traffic_scan(&mut self, now: u64, roll: impl FnOnce(u64) -> u32) -> Option<TrafficScan> {
        if now.saturating_sub(self.last_traffic_scan_ms) < TRAFFIC_SCAN_INTERVAL_MS {
            return None;
        }
        self.last_traffic_scan_ms = now;
        let elapsed = now.saturating_sub(self.client_entered_phase_ms);
        let notice = self.solo_outfit.twerk_notice();
        if elapsed < notice.min_delay_ms {
            return None;
        }
        self.notice_roll_counter = self.notice_roll_counter.wrapping_add(1);
        if roll(self.notice_roll_counter) >= notice.chance_pct {
            return None;
        }
        Some(if elapsed >= notice.parked_delay_ms {
            TrafficScan::PassingThenParked
        } else {
            TrafficScan::PassingOnly
        })
    }

    const fn new() -> Self {
        Self {
            nearby_pole: None,
            snapped_stage_poles: Vec::new(),
            last_pole_scan_ms: 0,
            last_logged_pole_sig: (0, 0),
            dance_mode: DanceMode::None,
            move_idx: 0,
            anim_req: None,
            active_anim: None,
            pending_stop_anim: None,
            pending_pole_exit: None,
            pending_pole_renudge_at_ms: 0,
            pole_ground_next_ms: 0,
            pole_ground_samples_left: 0,
            pole_cam_id: -1,
            pole_cam_rendering: false,
            pole_cam_initialized: false,
            pole_cam_yaw: 0.0,
            pole_cam_pitch: 0.08,
            pole_cam_dist: 1.80,
            pole_cam_fov: 45.0,
            pole_cam_smooth_focus: Vec3::ZERO,
            pole_cam_smooth_dist: 1.80,
            pole_cam_ceiling_z: 0.0,
            pole_cam_wall_dist: 1.80,
            pole_cam_last_probe_ms: 0,
            pole_cam_delta_yaw: 0.0,
            pole_cam_delta_pitch: 0.0,
            pole_cam_delta_dist: 0.0,
            solo_outfit: SoloOutfitStage::Clothed,
            pending_clear_player_tasks: false,
            pending_clear_force_idle: false,
            solicit: SolicitPhase::Idle,
            client_ped: 0,
            client_veh: 0,
            client_configured: false,
            client_exited_car_cmd_sent: false,
            taxi_ride_flags_applied: false,
            driver_door_locked: false,
            client_enter_task_active: false,
            player_enter_task_active: false,
            pending_clear_player_ride_flags: false,
            pending_player_board_car: false,
            client_entered_phase_ms: 0,
            last_traffic_scan_ms: 0,
            notice_roll_counter: 0,
            last_scan_log_ms: 0,
            last_drive_cmd_ms: 0,
            spawn_roster_idx: 0,
            spawn_target_veh: 0,
            spawn_model_req: None,
            spawn_look_checked: false,
            spawn_look12: None,
            spawn_look_wait_ms: 0,
            pending_release_model_req: false,
            pullup_pos: Vec3::ZERO,
            pull_over_closest_m: f32::MAX,
            drive_refusals: 0,
            scanned_cars: Vec::new(),
            last_running_tick_ms: 0,
            ride: RideProgress::IDLE,
            rejected_spot: None,
            spot_kind: SpotKind::Street,
            pulling_over_to_park: false,
            client_car_hold: None,
            client_was_spawned: false,
            client_source: ClientSource::Both,
            agreed_rate_usd: RATE_KEEP_OUTFIT_USD,
            agreed_naked: false,
            park_early_requested: false,
            car_still_since_ms: 0,
            both_seated_since_ms: 0,
            player_out_of_car_since_ms: 0,
            last_car_pos: Vec3::ZERO,
            last_car_check_ms: 0,
            spot_walked_out: false,
            spot_primary_target: None,
            spot_secondary_target: None,
            last_group_check_ms: 0,
            pending_launch_scene: None,
            pending_payout_usd: 0,
            pending_cash_verify: None,
            pending_dismiss_client: None,
            client_original_relationship: None,
            player_exit_deadline_ms: 0,
            player_exit_requested: false,
            declined_vehs: Vec::new(),
            ambient: crate::ambient::Schedule::new(),
            ambient_declined_peds: crate::flirt::CooldownList::new(),
            pending_walk_up: None,
            walk_up_handle: None,
            walk_up_launch_ready: false,
            walk_up_attracted_by_dance: false,
            blip_handle: 0,
            blip_wants_route: false,
            desired_blip_pos: None,
            last_blip_update_ms: 0,
            desired_objective: None,
            last_objective_sent: String::new(),
            last_objective_ms: 0,
            prompt_primary: None,
            prompt_secondary: None,
            prompt_cancel: None,
            prompts_dirty: false,
            was_club_owned: false,
        }
    }
}

static STATE: Mutex<EscortState> = Mutex::new(EscortState::new());
static ENABLED: AtomicBool = AtomicBool::new(true);
static SOLICIT_ENABLED: AtomicBool = AtomicBool::new(true);
static HAS_SCRIPT_WORK: AtomicBool = AtomicBool::new(false);
static HAS_TID0_WORK: AtomicBool = AtomicBool::new(false);
static OUTFIT_RESTORED: AtomicBool = AtomicBool::new(false);
static DANCE_OR_SOLICIT_ACTIVE: AtomicBool = AtomicBool::new(false);
static LAST_CLIENT_HANDLE: AtomicU32 = AtomicU32::new(0);
static NEAR_POLE_FAST: AtomicBool = AtomicBool::new(false);
static POLE_CAM_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Lock-free check for whether `escort` has queued main-thread (`tid == 0`) ped task/transform work.
pub fn has_tid0_work() -> bool {
    HAS_TID0_WORK.load(Ordering::Acquire)
}

/// Lock-free check for whether Lucia is actively dancing (pole/twerk) or running street solicitation.
pub fn is_active_dance_or_solicit_fast() -> bool {
    DANCE_OR_SOLICIT_ACTIVE.load(Ordering::Acquire)
}

/// Lock-free check for whether Lucia is standing near a real stripper pole.
pub fn is_near_pole_fast() -> bool {
    NEAR_POLE_FAST.load(Ordering::Acquire)
}

/// Whether `handle` is the client Lucia last dealt with.
pub fn is_last_client(handle: u32) -> bool {
    LAST_CLIENT_HANDLE.load(Ordering::Acquire) == handle
}

fn sync_active_atomic(st: &EscortState) {
    DANCE_OR_SOLICIT_ACTIVE.store(
        st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle,
        Ordering::Release,
    );
}

fn sync_tid0_work_atomic(st: &EscortState) {
    let has_t0 = st.pending_stop_anim.is_some()
        || st.pending_clear_player_tasks
        || st.pending_pole_exit.is_some()
        || st.anim_req.is_some_and(|r| !r.dispatched && r.dict_loaded);
    HAS_TID0_WORK.store(has_t0, Ordering::Release);
}

/// Lock-free check for whether the native `camScriptDirector` third-person pole camera is active.
pub fn is_pole_cam_active() -> bool {
    POLE_CAM_ACTIVE.load(Ordering::Acquire)
}

/// Accumulates smooth orbit/zoom deltas (Controller Right Stick + LT/RT, Mouse X/Y + Wheel)
/// for the active native `camScriptDirector` third-person pole camera.
pub fn adjust_pole_cam_orbit(dyaw: f32, dpitch: f32, ddist: f32) {
    if !POLE_CAM_ACTIVE.load(Ordering::Acquire) {
        return;
    }
    if let Ok(mut st) = STATE.try_lock() {
        if dyaw.is_finite() {
            st.pole_cam_delta_yaw += dyaw;
        }
        if dpitch.is_finite() {
            st.pole_cam_delta_pitch += dpitch;
        }
        if ddist.is_finite() {
            st.pole_cam_delta_dist += ddist;
        }
    }
}

/// Pure geometric solver for the native `camScriptDirector` third-person pole orbit camera.
/// Places the camera cleanly behind `focus` at `(yaw, pitch, safe_dist)` while clamping Z
/// strictly below `ceiling_z - 0.30m` and above `floor_z + 0.45m` so climbing high under a
/// low nightclub stage canopy smoothly tilts up without ever clipping or zooming in.
fn compute_pole_script_cam_pose(
    focus: Vec3,
    floor_z: f32,
    ceiling_z: f32,
    yaw: f32,
    pitch: f32,
    safe_dist: f32,
) -> Vec3 {
    let dist = safe_dist.clamp(1.15, 2.45);
    let min_z = floor_z + 0.45;
    let max_z = (ceiling_z - 0.30).max(floor_z + 1.15);
    let raw_z = focus.z + pitch.sin() * dist;
    let cam_z = raw_z.clamp(min_z, max_z);
    let dz = cam_z - focus.z;
    let horiz_dist = (dist * dist - dz * dz)
        .max(1.05 * 1.05)
        .sqrt()
        .min(dist);
    Vec3::new(
        focus.x + yaw.sin() * horiz_dist,
        focus.y + yaw.cos() * horiz_dist,
        cam_z,
    )
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
    if !on {
        request_abort("switch off");
    }
}

pub fn solicit_enabled() -> bool {
    SOLICIT_ENABLED.load(Ordering::Relaxed)
}

pub fn set_solicit_enabled(on: bool) {
    SOLICIT_ENABLED.store(on, Ordering::Relaxed);
}

#[inline]
pub fn has_script_work() -> bool {
    HAS_SCRIPT_WORK.load(Ordering::Acquire)
}

// ============================================================================
// Pure Geometry & Selection Helpers (Unit-Tested)
// ============================================================================

#[inline]
fn is_catalog_stripper_pole(key64: u64) -> bool {
    key64 != 0 && STRIPPER_POLE_KEYS.contains(&key64)
}

/// Validates whether an indoor upright prop's local AABB matches a real floor-to-ceiling stripper pole.
#[inline]
fn is_geometric_indoor_pole(bb_min: Vec3, bb_max: Vec3, up_z: f32) -> bool {
    if up_z < 0.96 {
        return false;
    }
    let sx = bb_max.x - bb_min.x;
    let sy = bb_max.y - bb_min.y;
    let sz = bb_max.z - bb_min.z;
    if !(0.03..=0.55).contains(&sx) || !(0.03..=0.55).contains(&sy) {
        return false;
    }
    let aspect = sx / sy.max(0.001);
    if !(0.50..=2.00).contains(&aspect) {
        return false;
    }
    (2.00..=9.50).contains(&sz)
}

/// Returns the local-space center of the metal pole cylinder inside a pole archetype.
/// For composite apartment lounge props (`nm16_apt1b_lounge_pole_tidy` / `nm16_apt1b_lounge_pole`),
/// the `CBaseModelInfo` outer AABB (`5.83m x 4.34m`) includes the surrounding zebra rug & floor
/// clutter, so we use the exact metal pole sub-drawable cylinder center verified in `levels.rpf`
/// (`@0x19c0`/`@0x1b30`: `min=(0.060,0.177,-1.384) max=(0.173,0.290,1.397)` -> `(+0.1163,+0.2332,+0.0066)`).
#[inline]
fn pole_local_cylinder_center(key64: u64, bb_min: Vec3, bb_max: Vec3) -> Vec3 {
    if key64 == APT_LOUNGE_POLE_TIDY_KEY || key64 == APT_LOUNGE_POLE_KEY {
        return Vec3::new(0.1163, 0.2332, 0.0066);
    }
    Vec3::new(
        0.5 * (bb_min.x + bb_max.x),
        0.5 * (bb_min.y + bb_max.y),
        0.5 * (bb_min.z + bb_max.z),
    )
}

/// Computes a vertical Z adjustment for a frozen pole-dance anchor so Lucia's lowest contact
/// bone (toes, feet, or floor-resting hand) sits flush on `floor_z` instead of floating above or
/// sinking into the stage deck. Leaves already-grounded poses (`|clearance| <= 0.035m`) and high
/// aerial climbs (`clearance > 0.65m`) untouched.
#[cfg(test)]
pub(crate) fn compute_pole_ground_z_adjustment(
    floor_z: f32,
    toe_min_z: Option<f32>,
    foot_min_z: Option<f32>,
    hand_min_z: Option<f32>,
) -> f32 {
    let mut sole_est = f32::MAX;
    if let Some(z) = toe_min_z {
        sole_est = sole_est.min(z - 0.035);
    }
    if let Some(z) = foot_min_z {
        sole_est = sole_est.min(z - 0.095);
    }
    if let Some(z) = hand_min_z {
        sole_est = sole_est.min(z - 0.045);
    }
    if !sole_est.is_finite() || sole_est > 1e8 {
        return 0.0;
    }
    let clearance = sole_est - floor_z;
    if clearance > 0.035 && clearance <= 0.65 {
        -clearance.clamp(0.0, 0.55)
    } else if clearance < -0.035 && clearance >= -0.45 {
        (-clearance).clamp(0.0, 0.35)
    } else {
        0.0
    }
}

/// Normalizes an angle in radians into `[-PI, PI]`.
#[inline]
fn normalize_yaw_rad(mut yaw: f32) -> f32 {
    while yaw > std::f32::consts::PI {
        yaw -= std::f32::consts::TAU;
    }
    while yaw < -std::f32::consts::PI {
        yaw += std::f32::consts::TAU;
    }
    yaw
}

/// Picks the closest yaw to `preferred_yaw` for which `is_open(yaw)` holds, sweeping symmetrically
/// in increasing angular steps so a player approaching from a stage lip or wall smoothly rotates
/// onto the nearest open solid stage deck facing the pole.
pub(crate) fn select_open_pole_yaw(preferred_yaw: f32, mut is_open: impl FnMut(f32) -> bool) -> f32 {
    const OFFSETS_DEG: &[f32] = &[
        0.0, 15.0, -15.0, 30.0, -30.0, 45.0, -45.0, 60.0, -60.0, 90.0, -90.0, 120.0, -120.0,
        150.0, -150.0, 180.0,
    ];
    for &deg in OFFSETS_DEG {
        let cand = normalize_yaw_rad(preferred_yaw + deg.to_radians());
        if is_open(cand) {
            return cand;
        }
    }
    normalize_yaw_rad(preferred_yaw)
}

/// Computes `(origin_pos, scene_yaw_rad, use_extract_initial_offset)` for native
/// `TASK_SCRIPTED_ANIMATION` pole dispatch:
/// - If `crClip::GetInitialTransform` reports a pole-local authored initial mover offset
///   (`0.02 < |xy| <= 0.85`, as in Rockstar's `joh@pole_dancer` / `club_joh_vip_pole_dancer` /
///   `delights@pole_dancer` clips), anchors the native scene origin directly on `pole_pos` (plus
///   any live user `nudge_pos`), rotates `scene_yaw_rad` so `clip_init.xy` lands directly on the
///   `WorldProbe`-verified open approach side `away = (+sin(eff_yaw), -cos(eff_yaw))` (preventing
///   clipping into the apartment coffee table / couch / stage edge!), and enables
///   `ANIM_FLAG_EXTRACT_INITIAL_OFFSET`.
///   Clips authored relative to the deck (`m.z >= 0.45`) anchor at `floor_z`; clips authored
///   relative to standing ped center (`m.z < 0.45`) anchor at `floor_z + PED_STANDING_HALF_HEIGHT`.
/// - If the clip has zero horizontal mover (`|xy| <= 0.02`, e.g. `ambient@scenarios@prop@stripperpole`
///   base clips) OR a room-scale cutscene offset (`|xy| > 0.85`, where the authored scene origin is
///   away from the pole), anchors directly at `compute_pole_move_anchor` with `scene_yaw_rad = eff_yaw`
///   and `use_extract = false` so Lucia never teleports into a nearby wall or furniture.
fn compute_native_pole_origin(
    pole_pos: Vec3,
    floor_z: f32,
    eff_yaw: f32,
    nudge_pos: Vec3,
    clip_init_mover: Option<Vec3>,
    mv: NativeDanceMove,
) -> (Vec3, f32, bool) {
    if let Some(m) = clip_init_mover {
        if let Some([px, py, pz]) = mv.scene_pole_local {
            // Room-origin vignette clip whose pole base sits at `P_local = (px, py, pz)` in
            // authored scene space (e.g. Lucia's `ig1_stripper_pole_interaction` in `nm16_apt_1`).
            // Rotate the scene around the pole so `rel = clip_init - P_local` starts along the
            // `WorldProbe`-verified open approach ray `away`, then offset `origin_pos = pole_pos
            // - R(scene_yaw) * P_local` so the authored pole at `P_local` maps dead-center onto
            // `pole_pos` (at `floor_z`) with `ANIM_FLAG_EXTRACT_INITIAL_OFFSET`.
            let rel_x = m.x - px;
            let rel_y = m.y - py;
            let desired_away_ang = eff_yaw - std::f32::consts::FRAC_PI_2;
            let scene_yaw_rad = if rel_x.hypot(rel_y) > 0.02 {
                normalize_yaw_rad(desired_away_ang - rel_y.atan2(rel_x))
            } else {
                normalize_yaw_rad(eff_yaw)
            };
            let (sy, cy) = scene_yaw_rad.sin_cos();
            let rx = cy * px - sy * py;
            let ry = sy * px + cy * py;
            return (
                Vec3::new(
                    pole_pos.x - rx + nudge_pos.x,
                    pole_pos.y - ry + nudge_pos.y,
                    floor_z - pz + nudge_pos.z,
                ),
                scene_yaw_rad,
                true,
            );
        }
        let xy = m.x.hypot(m.y);
        if xy > 0.02 && xy <= 0.85 {
            let origin_z = if m.z >= 0.45 {
                floor_z
            } else {
                floor_z + PED_STANDING_HALF_HEIGHT
            };
            // Desired open-space angle `away = (+sin(eff_yaw), -cos(eff_yaw))` has polar angle
            // `eff_yaw - FRAC_PI_2`; rotating `clip_init` by `scene_yaw_rad` lands it on `away`.
            let desired_away_ang = eff_yaw - std::f32::consts::FRAC_PI_2;
            let clip_ang = m.y.atan2(m.x);
            let scene_yaw_rad = normalize_yaw_rad(desired_away_ang - clip_ang);
            return (
                Vec3::new(
                    pole_pos.x + nudge_pos.x,
                    pole_pos.y + nudge_pos.y,
                    origin_z + nudge_pos.z,
                ),
                scene_yaw_rad,
                true,
            );
        }
    }
    let anchor = compute_pole_move_anchor(
        pole_pos,
        floor_z,
        eff_yaw,
        mv.grip_right,
        mv.grip_fwd,
        mv.base_z_offset,
    )
    .add(nudge_pos);
    (anchor, normalize_yaw_rad(eff_yaw), false)
}

/// Computes Lucia's world anchor position for a specific pole move with measured local hand-grip
/// offset `(grip_right, grip_fwd)` and frame-0 `base_z_offset`, placing her gripping hand(s)
/// dead-center on `pole_center` and her feet/floor-hand flush on `floor_z`.
#[inline]
fn compute_pole_move_anchor(
    pole_center: Vec3,
    floor_z: f32,
    yaw: f32,
    grip_right: f32,
    grip_fwd: f32,
    base_z_offset: f32,
) -> Vec3 {
    // Engine basis: fwd = (-sin(yaw), cos(yaw)), right = (cos(yaw), sin(yaw))
    let (sy, cy) = yaw.sin_cos();
    let fx = -sy;
    let fy = cy;
    let rx = cy;
    let ry = sy;
    Vec3::new(
        pole_center.x - rx * grip_right - fx * grip_fwd,
        pole_center.y - ry * grip_right - fy * grip_fwd,
        floor_z + PED_STANDING_HALF_HEIGHT + base_z_offset,
    )
}

/// Computes `(anchor_pos, stand_yaw, exit_pos, exit_yaw)` for a chosen `stand_yaw` facing the pole.
#[inline]
fn compute_pole_transforms_with_yaw(
    pole_center: Vec3,
    floor_z: f32,
    stand_yaw: f32,
    mv: NativeDanceMove,
    exit_standoff: f32,
) -> (Vec3, f32, Vec3, f32) {
    let (sy, cy) = stand_yaw.sin_cos();
    // `fwd = (-sy, cy)` points toward the pole; `away = (sy, -cy)` points away from the pole.
    let anchor = compute_pole_move_anchor(
        pole_center,
        floor_z,
        stand_yaw,
        mv.grip_right,
        mv.grip_fwd,
        mv.base_z_offset,
    );
    let exit_pos = Vec3::new(
        pole_center.x + sy * exit_standoff,
        pole_center.y - cy * exit_standoff,
        floor_z + PED_STANDING_HALF_HEIGHT,
    );
    (anchor, stand_yaw, exit_pos, stand_yaw)
}

/// Computes `(anchor_pos, stand_yaw, exit_pos, exit_yaw)` for pole dancing:
/// - `stand_yaw` faces toward the pole from Lucia's approach side so she dances on the open room side.
/// - `anchor_pos` applies the active move's measured `(grip_right, grip_fwd, base_z_offset)` so her
///   gripping hand(s) wrap dead-center around the real metal pole cylinder and her feet sit flush.
/// - `exit_pos` is a safe grounded dismount point `POLE_EXIT_STANDOFF_M` clear of the pole on her
///   approach side, used BEFORE re-enabling collision & unfreezing on Stop Dancing.
#[cfg(test)]
fn compute_pole_transforms(
    pole_center: Vec3,
    floor_z: f32,
    player_pos: Vec3,
    mv: NativeDanceMove,
) -> (Vec3, f32, Vec3, f32) {
    let mut away = Vec3::new(player_pos.x - pole_center.x, player_pos.y - pole_center.y, 0.0);
    let len = (away.x * away.x + away.y * away.y).sqrt();
    if len < 0.05 {
        away = Vec3::new(0.0, -1.0, 0.0);
    } else {
        away.x /= len;
        away.y /= len;
    }
    // Facing TOWARD pole (`-away`), matching engine `fwd = (-sin(yaw), cos(yaw))`.
    let to_pole = Vec3::new(-away.x, -away.y, 0.0);
    let yaw = (-to_pole.x).atan2(to_pole.y);
    compute_pole_transforms_with_yaw(pole_center, floor_z, yaw, mv, POLE_EXIT_STANDOFF_M)
}

/// Selects the true flat floor Z around an apartment or non-stage pole from candidate downward
/// `WorldProbe` hits, rejecting elevated furniture surfaces (glass coffee table, couch cushions,
/// pole base flanges > `player_floor_z + 0.12m`) and drop-offs (< `player_floor_z - 0.22m`).
pub(crate) fn select_flat_pole_floor_z(player_floor_z: f32, candidate_hits: &[f32]) -> f32 {
    let mut min_valid = f32::INFINITY;
    let mut valid = [0.0f32; 8];
    let mut count = 0usize;
    for &z in candidate_hits {
        if z.is_finite() && z <= player_floor_z + 0.12 && z >= player_floor_z - 0.22 {
            if count < valid.len() {
                valid[count] = z;
                count += 1;
            }
            if z < min_valid {
                min_valid = z;
            }
        }
    }
    if count == 0 {
        return player_floor_z;
    }
    let mut sum = 0.0f32;
    let mut n = 0usize;
    for &z in &valid[..count] {
        if (z - min_valid) <= 0.04 {
            sum += z;
            n += 1;
        }
    }
    (sum / (n.max(1) as f32)).clamp(player_floor_z - 0.15, player_floor_z + 0.12)
}

/// Checks via live `WorldProbe` whether standing at `yaw` facing `pole_center` keeps Lucia squarely
/// on solid same-level floor/stage deck (`|deck_z - floor_z| <= 0.14m`) with horizontal clearance
/// behind her at chest height (`+1.05m`) and optionally knee/coffee-table height (`+0.42m`).
fn is_pole_yaw_open_on_deck(pole_center: Vec3, floor_z: f32, yaw: f32, check_low_furniture: bool) -> bool {
    let (sy, cy) = yaw.sin_cos();
    let back_x = sy;
    let back_y = -cy;
    // 1) Solid same-level floor where Lucia stands (0.48m back from pole axis)
    let sx = pole_center.x + back_x * 0.48;
    let sy_p = pole_center.y + back_y * 0.48;
    let Some(hit) = probe_world_ray(
        Vec3::new(sx, sy_p, floor_z + 0.85),
        Vec3::new(sx, sy_p, floor_z - 0.85),
        WORLD_PROBE_FLAGS_MAP,
    ) else {
        return false;
    };
    if (hit.z - floor_z).abs() > 0.14 {
        return false;
    }
    // 2) Horizontal clearance behind Lucia at chest height (skip the pole's own 0.10m core)
    let clear_start = Vec3::new(pole_center.x + back_x * 0.12, pole_center.y + back_y * 0.12, floor_z + 1.05);
    let clear_end = Vec3::new(pole_center.x + back_x * 0.65, pole_center.y + back_y * 0.65, floor_z + 1.05);
    if probe_world_ray(clear_start, clear_end, WORLD_PROBE_FLAGS_MAP_AND_PROPS).is_some() {
        return false;
    }
    // 3) Low furniture clearance (coffee table / couch / ottoman at +0.42m above floor)
    if check_low_furniture {
        let low_start = Vec3::new(pole_center.x + back_x * 0.14, pole_center.y + back_y * 0.14, floor_z + 0.42);
        let low_end = Vec3::new(pole_center.x + back_x * 0.68, pole_center.y + back_y * 0.68, floor_z + 0.42);
        if probe_world_ray(low_start, low_end, WORLD_PROBE_FLAGS_MAP_AND_PROPS).is_some() {
            return false;
        }
    }
    true
}

/// Live `WorldProbe`-validated variant of `compute_pole_transforms`: keeps Lucia's natural approach
/// direction when open on the floor/stage deck, and smoothly rotates to the nearest open angle
/// (preferring full knee+chest clearance away from low furniture like the apartment coffee table)
/// if the approach direction would hang off a stage edge or clip a table/wall/railing.
fn compute_pole_transforms_live(
    pole_center: Vec3,
    floor_z: f32,
    player_pos: Vec3,
    mv: NativeDanceMove,
) -> (Vec3, f32, Vec3, f32) {
    let mut away = Vec3::new(player_pos.x - pole_center.x, player_pos.y - pole_center.y, 0.0);
    let len = (away.x * away.x + away.y * away.y).sqrt();
    if len < 0.05 {
        away = Vec3::new(0.0, -1.0, 0.0);
    } else {
        away.x /= len;
        away.y /= len;
    }
    let preferred_yaw = away.x.atan2(-away.y); // same as (-(-away.x)).atan2(-away.y)
    let mut any_full_open = false;
    let stand_yaw_full = select_open_pole_yaw(preferred_yaw, |y| {
        let ok = is_pole_yaw_open_on_deck(pole_center, floor_z, y, true);
        if ok {
            any_full_open = true;
        }
        ok
    });
    let stand_yaw = if any_full_open {
        stand_yaw_full
    } else {
        select_open_pole_yaw(preferred_yaw, |y| {
            is_pole_yaw_open_on_deck(pole_center, floor_z, y, false)
        })
    };
    // Ensure exit point lands on solid stage deck too (pull in to 0.50m if 0.78m is past the lip).
    let (sy, cy) = stand_yaw.sin_cos();
    let ex_full_x = pole_center.x + sy * POLE_EXIT_STANDOFF_M;
    let ex_full_y = pole_center.y - cy * POLE_EXIT_STANDOFF_M;
    let full_exit_ok = probe_world_ray(
        Vec3::new(ex_full_x, ex_full_y, floor_z + 0.85),
        Vec3::new(ex_full_x, ex_full_y, floor_z - 0.85),
        WORLD_PROBE_FLAGS_MAP,
    )
    .is_some_and(|h| (h.z - floor_z).abs() <= 0.18);
    let exit_standoff = if full_exit_ok { POLE_EXIT_STANDOFF_M } else { 0.50 };
    compute_pole_transforms_with_yaw(pole_center, floor_z, stand_yaw, mv, exit_standoff)
}

fn ambient_ped_positions() -> Vec<Vec3> {
    let mut positions = Vec::new();
    for_each_live_ped(local_player_ped().unwrap_or(0), |ped, pos, _| {
        if !is_ped_dead_or_dying(ped) {
            positions.push(pos);
        }
    });
    positions
}

fn crowd_at(peds: &[Vec3], spot: Vec3) -> usize {
    peds.iter().filter(|ped| ped.dist_2d(spot) <= SPOT_CROWD_RADIUS_M).count()
}

fn is_rejected_spot(rejected: Option<Vec3>, spot: Vec3) -> bool {
    rejected.is_some_and(|bad| bad.dist_2d(spot) < SPOT_REJECT_RADIUS_M)
}

/// Whether nobody but the player and `client` is around `spot`.
fn is_deserted(spot: Vec3, client: usize) -> bool {
    let mut deserted = true;
    for_each_live_ped(local_player_ped().unwrap_or(0), |ped, pos, _| {
        if ped != client && !is_ped_dead_or_dying(ped) && pos.dist_2d(spot) <= SPOT_CROWD_RADIUS_M {
            deserted = false;
        }
    });
    deserted
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpotKind {
    Street,
    /// Cars parked side by side, in a parking lot or in bays along a street.
    ParkingRow,
    Alley,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct SecludedSpot {
    pos: Vec3,
    kind: SpotKind,
}

#[derive(Clone, Copy)]
struct ParkedCar {
    pos: Vec3,
    forward: Vec3,
}

impl ParkedCar {
    fn right(self) -> Vec3 {
        Vec3::new(self.forward.y, -self.forward.x, 0.0)
    }

    fn is_side_by_side_with(self, other: ParkedCar) -> bool {
        let offset = other.pos.sub(self.pos);
        self.forward.dot(other.forward).abs() >= 0.95
            && offset.dot(self.forward).abs() <= PARKING_ROW_OFFSET_M
            && PARKING_ROW_GAP_M.contains(&offset.dot(self.right()).abs())
            && offset.z.abs() <= PARKING_ROW_OFFSET_M
    }

    fn is_between_walls(self) -> bool {
        let from = Vec3::new(self.pos.x, self.pos.y, self.pos.z + ALLEY_PROBE_HEIGHT_M);
        [ALLEY_WALL_DISTANCE_M, -ALLEY_WALL_DISTANCE_M]
            .into_iter()
            .all(|side_m| probe_world_ray(from, from.add(self.right().scale(side_m)), WORLD_PROBE_FLAGS_MAP).is_some())
    }
}

/// Quietest first and then nearest.
fn rank_spots(origin: Vec3, mut spots: Vec<SecludedSpot>, peds: &[Vec3]) -> Vec<SecludedSpot> {
    let disturbance =
        |spot: &SecludedSpot| crowd_at(peds, spot.pos) + if spot.kind == SpotKind::Street { STREET_PARKING_PENALTY } else { 0 };
    spots.sort_by(|a, b| {
        disturbance(a)
            .cmp(&disturbance(b))
            .then(origin.dist_2d(a.pos).total_cmp(&origin.dist_2d(b.pos)))
    });
    spots
}

/// Ground right under a parked car. `None` for boats, which only have the seabed far below, and for interiors.
fn outdoor_ground_under_car(car: Vec3) -> Option<Vec3> {
    if get_interior_at_coords(car) != 0 {
        return None;
    }
    probe_world_ray(
        Vec3::new(car.x, car.y, car.z + 0.5),
        Vec3::new(car.x, car.y, car.z - 2.0),
        WORLD_PROBE_FLAGS_MAP,
    )
}

/// Picks where the client drives to: next to a quiet parked car, since those stand where cars can get to,
/// preferably in a parking lot or an alley.
/// Without one, scores 8 `WorldProbe`-validated dry-ground candidates `215m..260m` away by lowest NPC density.
fn pick_secluded_spot(origin: Vec3, veh_fwd: Vec3, client_veh: usize, rejected: Option<Vec3>) -> SecludedSpot {
    let peds = ambient_ped_positions();
    let mut parked_cars = Vec::new();
    for_each_live_vehicle(|veh, pos| {
        if veh != client_veh && is_empty_civilian_car(veh) {
            if let Some((_, forward, _, _)) = entity_basis_and_pos(veh) {
                parked_cars.push(ParkedCar { pos, forward });
            }
        }
    });
    let spots = parked_cars
        .iter()
        .filter(|car| SPOT_DISTANCE_M.contains(&origin.dist_2d(car.pos)) && !is_rejected_spot(rejected, car.pos))
        .map(|car| SecludedSpot {
            pos: car.pos,
            kind: if car.is_between_walls() {
                SpotKind::Alley
            } else if parked_cars.iter().any(|other| car.is_side_by_side_with(*other)) {
                SpotKind::ParkingRow
            } else {
                SpotKind::Street
            },
        })
        .collect();
    if let Some(spot) = rank_spots(origin, spots, &peds)
        .into_iter()
        .find_map(|spot| outdoor_ground_under_car(spot.pos).map(|pos| SecludedSpot { pos, ..spot }))
    {
        return spot;
    }

    let base_yaw = (-veh_fwd.x).atan2(veh_fwd.y);
    let mut best: Option<(Vec3, f32)> = None;
    for &(d_yaw, dist) in &[
        (0.40f32, 235.0f32),
        (-0.40, 235.0),
        (0.90, 215.0),
        (-0.90, 215.0),
        (1.45, 225.0),
        (-1.45, 225.0),
        (0.0, 260.0),
        (std::f32::consts::PI, 220.0),
    ] {
        let y = base_yaw + d_yaw;
        let cand_x = origin.x - y.sin() * dist;
        let cand_y = origin.y + y.cos() * dist;
        if let Some(hit) = probe_world_ray(
            Vec3::new(cand_x, cand_y, origin.z + 40.0),
            Vec3::new(cand_x, cand_y, origin.z - 25.0),
            WORLD_PROBE_FLAGS_MAP,
        ) {
            if hit.z > 1.2 && (hit.z - origin.z).abs() < 28.0 && !is_rejected_spot(rejected, hit) {
                let score = (crowd_at(&peds, hit) as f32) * 140.0 + (dist - 230.0).abs() + d_yaw.abs() * 15.0;
                if best.map_or(true, |b| score < b.1) {
                    best = Some((hit, score));
                }
            }
        }
    }
    // Last resort: ~210m ahead along the road direction at current elevation.
    let pos = best.map_or(
        Vec3::new(origin.x - base_yaw.sin() * 210.0, origin.y + base_yaw.cos() * 210.0, origin.z),
        |(hit, _)| hit,
    );
    SecludedSpot { pos, kind: SpotKind::Street }
}

/// Probes the solid stage deck surface directly around `(cx, cy)` using 4 cardinal offsets at
/// `r = 0.35m` (avoiding the pole's own flange/cap while always hitting the raised stage deck
/// even if the player is standing on the lower club floor next to the stage).
fn probe_stage_deck_floor_z(cx: f32, cy: f32, ref_ped_z: f32) -> Option<f32> {
    let mut hits = [0.0f32; 4];
    let mut count = 0usize;
    let ray_top = ref_ped_z + 0.70;
    let ray_bot = ref_ped_z - 2.20;
    let max_valid_z = ref_ped_z + 0.55;
    for &(ox, oy) in &[(0.35f32, 0.0f32), (-0.35, 0.0), (0.0, 0.35), (0.0, -0.35)] {
        if let Some(h) = probe_world_ray(
            Vec3::new(cx + ox, cy + oy, ray_top),
            Vec3::new(cx + ox, cy + oy, ray_bot),
            WORLD_PROBE_FLAGS_MAP,
        ) {
            if h.z <= max_valid_z {
                hits[count] = h.z;
                count += 1;
            }
        }
    }
    if count == 0 {
        return None;
    }
    // Highest valid deck hits correspond to the raised stage deck (ignoring any single ray that
    // stepped off the stage lip onto the lower floor); average hits within 0.10m of the max.
    let max_z = hits[..count].iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut sum = 0.0f32;
    let mut n = 0usize;
    for &z in &hits[..count] {
        if (max_z - z) <= 0.10 {
            sum += z;
            n += 1;
        }
    }
    Some(sum / (n.max(1) as f32))
}

/// Scans live physics geometry around `origin` at waist/chest/overhead heights to find the
/// exact physical center `(x, y)` and stage-deck `floor_z` of a thin vertical floor-to-ceiling
/// brass stripper pole baked into an interior stage mesh.
/// Returns `(pole_center, pole_floor_z, measured_radius, dist_from_origin)`.
fn probe_physical_stage_brass_pole(origin: Vec3, scan_floor_z: f32) -> Option<(Vec3, f32, f32, f32)> {
    const N_DIRS: usize = 36;
    const MAX_SCAN_M: f32 = 2.15;
    let z_low = scan_floor_z + 0.70;
    let z_mid = scan_floor_z + 1.30;
    let z_high = scan_floor_z + 1.85;

    let mut best: Option<(Vec3, f32, f32, f32)> = None;
    for i in 0..N_DIRS {
        let ang = (i as f32) * (std::f32::consts::TAU / N_DIRS as f32);
        let dir_x = ang.cos();
        let dir_y = ang.sin();
        let perp_x = -dir_y;
        let perp_y = dir_x;

        let s_mid = Vec3::new(origin.x, origin.y, z_mid);
        let e_mid = Vec3::new(origin.x + dir_x * MAX_SCAN_M, origin.y + dir_y * MAX_SCAN_M, z_mid);
        let Some(hit_mid) = probe_world_ray(s_mid, e_mid, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            continue;
        };
        let d_mid = ((hit_mid.x - origin.x).powi(2) + (hit_mid.y - origin.y).powi(2)).sqrt();
        if !(0.12..=2.05).contains(&d_mid) {
            continue;
        }
        if best.is_some_and(|(_, _, _, bd)| d_mid >= bd + 0.08) {
            continue;
        }

        // 1) Vertical continuity check: a real floor-to-ceiling brass pole hits at the exact same
        // XY distance at waist (0.90m), chest (1.55m), and overhead (2.25m) heights.
        let s_lo = Vec3::new(origin.x, origin.y, z_low);
        let e_lo = Vec3::new(origin.x + dir_x * (d_mid + 0.25), origin.y + dir_y * (d_mid + 0.25), z_low);
        let Some(hit_lo) = probe_world_ray(s_lo, e_lo, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            continue;
        };
        let d_lo = ((hit_lo.x - origin.x).powi(2) + (hit_lo.y - origin.y).powi(2)).sqrt();
        if (d_lo - d_mid).abs() > 0.09 {
            continue;
        }

        let s_hi = Vec3::new(origin.x, origin.y, z_high);
        let e_hi = Vec3::new(origin.x + dir_x * (d_mid + 0.25), origin.y + dir_y * (d_mid + 0.25), z_high);
        let Some(hit_hi) = probe_world_ray(s_hi, e_hi, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            continue;
        };
        let d_hi = ((hit_hi.x - origin.x).powi(2) + (hit_hi.y - origin.y).powi(2)).sqrt();
        if (d_hi - d_mid).abs() > 0.09 {
            continue;
        }

        // 2) Thin-pole width check: parallel tangent rays offset ±0.11m perpendicular MUST pass
        // cleanly past the pole (eliminates walls, structural columns, railing posts, and backdrops).
        let mut blocked_side = false;
        for side in [-0.11f32, 0.11f32] {
            let sx = origin.x + perp_x * side;
            let sy = origin.y + perp_y * side;
            let st = Vec3::new(sx, sy, z_mid);
            let en = Vec3::new(sx + dir_x * (d_mid + 0.16), sy + dir_y * (d_mid + 0.16), z_mid);
            if let Some(sh) = probe_world_ray(st, en, WORLD_PROBE_FLAGS_MAP_AND_PROPS) {
                let sd = ((sh.x - sx).powi(2) + (sh.y - sy).powi(2)).sqrt();
                if sd <= d_mid + 0.12 {
                    blocked_side = true;
                    break;
                }
            }
        }
        if blocked_side {
            continue;
        }

        // 3) Sub-centimeter transverse silhouette scan across [-0.105, +0.105]m to pinpoint the
        // exact physical center & radius of the brass cylinder (rejects posts wider than 0.060m).
        let mut t_min = 0.0f32;
        let mut t_max = 0.0f32;
        let mut d_closest = d_mid;
        let mut hit_any = false;
        for step in -7i32..=7i32 {
            let t = (step as f32) * 0.015;
            let sx = origin.x + perp_x * t;
            let sy = origin.y + perp_y * t;
            let st = Vec3::new(sx, sy, z_mid);
            let en = Vec3::new(sx + dir_x * (d_mid + 0.22), sy + dir_y * (d_mid + 0.22), z_mid);
            if let Some(sh) = probe_world_ray(st, en, WORLD_PROBE_FLAGS_MAP_AND_PROPS) {
                let sd = ((sh.x - sx).powi(2) + (sh.y - sy).powi(2)).sqrt();
                if (sd - d_mid).abs() <= 0.10 {
                    if !hit_any {
                        t_min = t;
                        t_max = t;
                        hit_any = true;
                    } else {
                        t_min = t_min.min(t);
                        t_max = t_max.max(t);
                    }
                    d_closest = d_closest.min(sd);
                }
            }
        }
        if !hit_any {
            continue;
        }
        let raw_radius = 0.5 * (t_max - t_min);
        if raw_radius > 0.060 {
            continue;
        }
        let t_mid = 0.5 * (t_min + t_max);
        let radius = raw_radius.clamp(0.022, 0.055);
        let cx = origin.x + dir_x * (d_closest + radius) + perp_x * t_mid;
        let cy = origin.y + dir_y * (d_closest + radius) + perp_y * t_mid;
        let pole_floor_z = probe_stage_deck_floor_z(cx, cy, origin.z).unwrap_or(scan_floor_z);
        let center = Vec3::new(cx, cy, pole_floor_z + 1.40);
        let dist = origin.dist_2d(center);
        if dist <= POLE_PROMPT_MAX_DIST_M && best.is_none_or(|(_, _, _, bd)| dist < bd) {
            best = Some((center, pole_floor_z, radius, dist));
        }
    }
    best
}

/// Upserts a live-probed physical stage brass cylinder into `cache` (merging within `0.60m` 2D).
fn upsert_snapped_stage_pole(cache: &mut Vec<(Vec3, f32, f32)>, center: Vec3, floor_z: f32, radius: f32) {
    for entry in cache.iter_mut() {
        if entry.0.dist_2d(center) <= 0.60 {
            entry.0 = center;
            entry.1 = floor_z;
            entry.2 = radius;
            return;
        }
    }
    if cache.len() < 12 {
        cache.push((center, floor_z, radius));
    }
}

/// Scans `CObjectPool`, `CBuildingPool`, and live stage physics collision for a real stripper pole
/// within `POLE_PROMPT_MAX_DIST_M`.
fn scan_nearby_stripper_pole(
    player_pos: Vec3,
    snapped_cache: &mut Vec<(Vec3, f32, f32)>,
) -> Option<StripperPoleTarget> {
    let indoors = get_interior_at_coords(player_pos) != 0;
    let on_shift = crate::strip_club::is_on_shift();
    if !indoors || !on_shift {
        snapped_cache.clear();
    }
    let mut best: Option<StripperPoleTarget> = None;

    let mut check_entity = |ent: usize, ent_pos: Vec3, is_building: bool| {
        if !entity_is_visible(ent) {
            return;
        }
        let d2 = player_pos.dist_2d(ent_pos);
        if d2 > 3.2 || (ent_pos.z - player_pos.z).abs() > 2.6 {
            return;
        }
        let Some((key64, bb_min, bb_max)) = entity_model_key64_and_aabb(ent) else {
            return;
        };
        let Some((right, fwd, up, raw_pos)) = entity_basis_and_pos(ent) else {
            return;
        };
        let catalog_hit = is_catalog_stripper_pole(key64);
        let geo_hit = !catalog_hit && indoors && is_geometric_indoor_pole(bb_min, bb_max, up.z);
        if !catalog_hit && !geo_hit {
            return;
        }
        // Transform the actual metal pole cylinder center into world space (using the verified
        // sub-drawable pole center for composite lounge+pole models like `nm16_apt1b_lounge_pole_tidy`).
        let mid = pole_local_cylinder_center(key64, bb_min, bb_max);
        let pole_center = Vec3::new(
            raw_pos.x + right.x * mid.x + fwd.x * mid.y + up.x * mid.z,
            raw_pos.y + right.y * mid.x + fwd.y * mid.y + up.y * mid.z,
            raw_pos.z + right.z * mid.x + fwd.z * mid.y + up.z * mid.z,
        );
        // Determine the true floor Z under the pole:
        // - For apartment / non-stage poles (`nm16_apt1b_lounge_pole*` or `!on_shift`), probe 4
        //   cardinal points at `r = 0.42m` plus under the player and reject any elevated furniture
        //   hit (glass coffee table, couch cushions, pole flange > `player_floor_z + 0.12m`).
        // - For raised club stage poles (`on_shift`), use `probe_stage_deck_floor_z` so approaching
        //   from the lower club floor still locks onto the raised stage deck.
        let is_apt_pole = key64 == APT_LOUNGE_POLE_TIDY_KEY || key64 == APT_LOUNGE_POLE_KEY;
        let player_floor_z = probe_world_ray(
            Vec3::new(player_pos.x, player_pos.y, player_pos.z + 0.40),
            Vec3::new(player_pos.x, player_pos.y, player_pos.z - 2.00),
            WORLD_PROBE_FLAGS_MAP,
        )
        .map(|h| h.z)
        .filter(|&z| (z - (player_pos.z - PED_STANDING_HALF_HEIGHT)).abs() <= 0.35)
        .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);
        let floor_z = if is_apt_pole || !on_shift {
            let mut hits = [0.0f32; 5];
            let mut n = 0usize;
            for &(ox, oy) in &[
                (0.42f32, 0.0f32),
                (-0.42, 0.0),
                (0.0, 0.42),
                (0.0, -0.42),
            ] {
                if let Some(h) = probe_world_ray(
                    Vec3::new(pole_center.x + ox, pole_center.y + oy, player_floor_z + 0.50),
                    Vec3::new(pole_center.x + ox, pole_center.y + oy, player_floor_z - 1.20),
                    WORLD_PROBE_FLAGS_MAP,
                ) {
                    hits[n] = h.z;
                    n += 1;
                }
            }
            hits[n] = player_floor_z;
            n += 1;
            select_flat_pole_floor_z(player_floor_z, &hits[..n])
        } else {
            probe_stage_deck_floor_z(pole_center.x, pole_center.y, player_pos.z)
                .unwrap_or(player_floor_z)
        };
        let center_z_min = raw_pos.z + bb_min.z;
        if geo_hit && (center_z_min - floor_z).abs() > 1.25 {
            return;
        }
        let dist_2d = player_pos.dist_2d(pole_center);
        if dist_2d > POLE_PROMPT_MAX_DIST_M {
            return;
        }
        if best.map_or(true, |b| {
            // Prefer exact catalog matches over geometric matches, then nearest distance.
            let b_cat = is_catalog_stripper_pole(b.key64);
            (catalog_hit && !b_cat) || (catalog_hit == b_cat && dist_2d < b.dist_2d)
        }) {
            best = Some(StripperPoleTarget {
                entity: ent,
                key64,
                is_building,
                world_pos: pole_center,
                raw_pos,
                bb_min,
                bb_max,
                floor_z,
                dist_2d,
            });
        }
    };

    for_each_live_object(|obj, pos| check_entity(obj, pos, false));
    for_each_live_building(|bldg, pos| check_entity(bldg, pos, true));

    // Priority 2 (Club stage poles baked into the stage mesh): probe live physics collision
    // directly for thin vertical floor-to-ceiling brass cylinders and snap/cache their exact
    // physical axis + stage-deck `floor_z` so they never flicker back to off-center dancer averages.
    if best.is_none() && indoors && on_shift {
        let player_floor_z = probe_world_ray(
            Vec3::new(player_pos.x, player_pos.y, player_pos.z + 0.40),
            Vec3::new(player_pos.x, player_pos.y, player_pos.z - 2.00),
            WORLD_PROBE_FLAGS_MAP,
        )
        .map(|h| h.z)
        .unwrap_or(player_pos.z - PED_STANDING_HALF_HEIGHT);

        if let Some((center, pole_floor_z, radius, _)) =
            probe_physical_stage_brass_pole(player_pos, player_floor_z)
        {
            upsert_snapped_stage_pole(snapped_cache, center, pole_floor_z, radius);
        }

        // Also refine any nearby captured stage dancer spot onto its exact physical brass cylinder
        // by probing from cardinal standoffs at stage-deck height if not yet cached.
        let captured = crate::strip_club::captured_stage_poles();
        for &seed in &captured {
            if player_pos.dist_2d(seed) > POLE_PROMPT_MAX_DIST_M + 0.65
                || (seed.z - player_pos.z).abs() > 1.5
            {
                continue;
            }
            if snapped_cache.iter().any(|(c, _, _)| c.dist_2d(seed) <= 0.75) {
                continue;
            }
            let deck_z = probe_stage_deck_floor_z(seed.x, seed.y, seed.z)
                .unwrap_or(seed.z - PED_STANDING_HALF_HEIGHT);
            for &(ox, oy) in &[(0.85f32, 0.0f32), (-0.85, 0.0), (0.0, 0.85), (0.0, -0.85)] {
                let origin = Vec3::new(seed.x + ox, seed.y + oy, deck_z + PED_STANDING_HALF_HEIGHT);
                if let Some((center, pole_floor_z, radius, _)) =
                    probe_physical_stage_brass_pole(origin, deck_z)
                {
                    if center.dist_2d(seed) <= 0.90 {
                        upsert_snapped_stage_pole(snapped_cache, center, pole_floor_z, radius);
                        break;
                    }
                }
            }
        }

        // Pick the nearest snapped physical brass cylinder within interaction range.
        for &(center, pole_floor_z, radius) in snapped_cache.iter() {
            let d2 = player_pos.dist_2d(center);
            if d2 > POLE_PROMPT_MAX_DIST_M
                || (pole_floor_z - (player_pos.z - PED_STANDING_HALF_HEIGHT)).abs() > 1.25
            {
                continue;
            }
            if best.map_or(true, |b| d2 < b.dist_2d) {
                best = Some(StripperPoleTarget {
                    entity: 0,
                    key64: 0x57A6_E000_0000_0002,
                    is_building: true,
                    world_pos: center,
                    raw_pos: center,
                    bb_min: Vec3::new(-radius, -radius, -1.40),
                    bb_max: Vec3::new(radius, radius, 1.80),
                    floor_z: pole_floor_z,
                    dist_2d: d2,
                });
            }
        }

        // Priority 3: only if a club's stage pole genuinely has zero physics cylinder nearby,
        // use the captured live stage dancer spot snapped to stage-deck floor Z.
        if best.is_none() {
            for pole_pos in captured {
                let d2 = player_pos.dist_2d(pole_pos);
                if d2 > POLE_PROMPT_MAX_DIST_M || (pole_pos.z - player_pos.z).abs() > 1.4 {
                    continue;
                }
                let floor_z = probe_stage_deck_floor_z(pole_pos.x, pole_pos.y, pole_pos.z)
                    .unwrap_or(player_floor_z);
                if best.map_or(true, |b| d2 < b.dist_2d) {
                    best = Some(StripperPoleTarget {
                        entity: 0,
                        key64: 0x57A6_E000_0000_0001,
                        is_building: true,
                        world_pos: Vec3::new(pole_pos.x, pole_pos.y, floor_z + 1.40),
                        raw_pos: pole_pos,
                        bb_min: Vec3::new(-0.06, -0.06, 0.0),
                        bb_max: Vec3::new(0.06, 0.06, 3.20),
                        floor_z,
                        dist_2d: d2,
                    });
                }
            }
        }
    }
    best
}

#[derive(Clone, Copy, Debug, Default)]
struct TrafficScanStats {
    total: u32,
    in_range: u32,
    size_ok: u32,
    seats_ok: u32,
    has_driver: u32,
    solo: u32,
    passing: u32,
    male_ok: u32,
    sample_reject: Option<(u32, u8, Option<u8>)>,
}

struct PassingClient {
    driver: usize,
    car: usize,
    car_pos: Vec3,
    /// Where his car gets closest to the player.
    passing_point: Vec3,
}

/// Scans live `CVehiclePool` for a civilian 2+ seat car about to drive past the player, with a live adult
/// male NPC alone in it, using the game's native `CSeatManager::GetPedInSeat`.
/// `scanned_cars` holds the car positions from `since_last_scan_ms` ago and is replaced by the current ones.
fn scan_passing_male_client(
    player: usize,
    player_pos: Vec3,
    declined: &[(usize, u64)],
    scanned_cars: &mut Vec<(usize, Vec3)>,
    since_last_scan_ms: u64,
    now_ms: u64,
) -> (Option<PassingClient>, TrafficScanStats) {
    let mut stats = TrafficScanStats::default();
    let mut nearest: Option<PassingClient> = None;
    let previous_cars = std::mem::take(scanned_cars);
    let since_last_scan_s = since_last_scan_ms.max(1) as f32 / 1000.0;
    for_each_live_vehicle(|veh, vpos| {
        stats.total += 1;
        if declined.iter().any(|&(v, until)| v == veh && now_ms < until) {
            return;
        }
        let d2 = player_pos.dist_2d(vpos);
        if !CLIENT_SCAN_RANGE_M.contains(&d2) || (vpos.z - player_pos.z).abs() > 7.5 {
            return;
        }
        stats.in_range += 1;
        scanned_cars.push((veh, vpos));
        let Some((_, forward, up, _)) = entity_basis_and_pos(veh) else {
            return;
        };
        if up.z < 0.85 {
            return;
        }
        let Some((_, bb_min, bb_max)) = entity_model_key64_and_aabb(veh) else {
            return;
        };
        let sx = bb_max.x - bb_min.x;
        let sy = bb_max.y - bb_min.y;
        // Civilian coupe/sedan/SUV/pickup (reject bikes, motorcycles, buses, semis).
        if !(1.35..=2.85).contains(&sx) || !(2.50..=6.60).contains(&sy) {
            return;
        }
        stats.size_ok += 1;
        let seats = vehicle_num_seats(veh).unwrap_or(2);
        if seats < 2 {
            return;
        }
        stats.seats_ok += 1;
        let Some(driver) = get_ped_in_vehicle_seat(veh, -1) else {
            return;
        };
        stats.has_driver += 1;
        if has_other_passengers(veh, driver, player) {
            return;
        }
        stats.solo += 1;
        let speed_mps = previous_cars
            .iter()
            .find(|&&(car, _)| car == veh)
            .map_or(0.0, |&(_, last_pos)| vpos.dist_2d(last_pos) / since_last_scan_s);
        let braking_m = speed_mps * speed_mps / (2.0 * CLIENT_BRAKING_MPS2);
        let Some(passing_point) = passing_point(vpos, forward, player_pos) else { return };
        if speed_mps < PASSING_CAR_MIN_SPEED_MPS
            || passing_point.dist_2d(vpos) < CLIENT_SCAN_RANGE_M.start() + braking_m
        {
            return;
        }
        stats.passing += 1;
        if driver == player
            || is_lucia_ped(driver)
            || !is_ped_live(driver)
            || is_ped_dead_or_dying(driver)
        {
            return;
        }
        if !is_ped_male_human(driver) {
            if stats.sample_reject.is_none() {
                stats.sample_reject = ped_gender_debug(driver);
            }
            return;
        }
        stats.male_ok += 1;
        if nearest.as_ref().map_or(true, |client| d2 < player_pos.dist_2d(client.car_pos)) {
            nearest = Some(PassingClient { driver, car: veh, car_pos: vpos, passing_point });
        }
    });
    (nearest, stats)
}

fn peds_in_car(car: usize) -> impl Iterator<Item = usize> {
    let seat_count = vehicle_num_seats(car).unwrap_or(2) as i32;
    (-1..seat_count - 1).filter_map(move |seat| get_ped_in_vehicle_seat(car, seat))
}

/// Whether anyone besides the client and Lucia is in his car.
fn has_other_passengers(car: usize, client: usize, player: usize) -> bool {
    peds_in_car(car).any(|ped| ped != client && ped != player)
}

/// Upright civilian car with 2+ seats and nobody inside.
fn is_empty_civilian_car(veh: usize) -> bool {
    let upright = entity_basis_and_pos(veh).is_some_and(|(_, _, up, _)| up.z >= 0.90);
    let car_sized = entity_model_key64_and_aabb(veh).is_some_and(|(_, bb_min, bb_max)| {
        (1.45..=2.75).contains(&(bb_max.x - bb_min.x)) && (2.80..=6.20).contains(&(bb_max.y - bb_min.y))
    });
    upright
        && car_sized
        && vehicle_num_seats(veh).unwrap_or(2) >= 2
        && peds_in_car(veh).next().is_none()
}

/// Scans live `CVehiclePool` for an empty upright 2+ seat civilian car (`10m..48m` away) that we
/// can seat a persistent `POPTYPE_MISSION` male companion client into (using `bootycall.rs`'s
/// proven companion spawner + `PED::SET_PED_INTO_VEHICLE` `0x04C0_3010`) when no male
/// driver has passed by for a while.
fn scan_nearby_parked_client_car(
    player_pos: Vec3,
    declined: &[(usize, u64)],
    now_ms: u64,
) -> Option<(usize, Vec3)> {
    let mut best: Option<(usize, Vec3, f32)> = None;
    for_each_live_vehicle(|veh, vpos| {
        if declined.iter().any(|&(v, until)| v == veh && now_ms < until) {
            return;
        }
        let d2 = player_pos.dist_2d(vpos);
        if !(10.0..=48.0).contains(&d2) || (vpos.z - player_pos.z).abs() > 6.5 {
            return;
        }
        if !is_empty_civilian_car(veh) {
            return;
        }
        // Prefer a car around ~20m away so the waiting client is right in view.
        let score = (d2 - 20.0).abs();
        if best.map_or(true, |b| score < b.2) {
            best = Some((veh, vpos, score));
        }
    });
    best.map(|(v, p, _)| (v, p))
}

fn prepare_male_anatomy(client: usize) {
    undress::register_ped_male_nude_profile(client, undress::detect_male_profile_for_ped(client));
    undress::request_preload_male_files(client);
}

fn accepted_client_phase(walk_up: bool) -> SolicitPhase {
    if walk_up { SolicitPhase::AtSecludedSpot } else { SolicitPhase::FollowToCar }
}

fn walk_up_lost(st: &EscortState) -> bool {
    st.walk_up_handle.is_some_and(|handle| {
        !is_ped_live(st.client_ped)
            || entity_handle(st.client_ped) != Some(handle)
            || is_ped_dead_or_dying(st.client_ped)
    })
}

fn cancel_walk_up(st: &mut EscortState, now: u64) {
    if let Some(handle) = st.walk_up_handle {
        st.ambient.skip(handle, now);
    }
    release_client_inner(st, false, now);
    resume_soliciting(st, now);
    set_desired_prompts(st, None, None, None);
    sync_active_atomic(st);
}

unsafe fn validate_walk_up_locked(st: &mut EscortState, now: u64) {
    use crate::rva::ActiveProtagonist::Lucia;
    if st.walk_up_handle.is_some() {
        // After handoff the scene owns its own cleanup and payout.
        if !matches!(st.solicit, SolicitPhase::InScene | SolicitPhase::PayoutAndDismiss) {
            if !enabled() || walk_up_lost(st) || !crate::ambient::free_roam() {
                cancel_walk_up(st, now);
            } else if !unsafe { crate::ambient::is_unowned_locked(st.client_ped) } {
                tracing::info!("intimacy/ambient: the game claimed the walk-up client");
                cancel_walk_up(st, now);
            } else if st.pending_launch_scene.is_some() && !st.walk_up_launch_ready {
                st.walk_up_launch_ready = true;
                // Defer model work until after player confirmation.
                prepare_male_anatomy(st.client_ped);
            }
        }
        return;
    }

    let Some(candidate) = st.pending_walk_up.take() else { return };
    let attracted_by_dance = st.solicit == SolicitPhase::Soliciting && st.dance_mode == DanceMode::StreetTwerk;
    let open_to_offers = crate::ambient::enabled() && st.solicit == SolicitPhase::Idle
        && st.dance_mode == DanceMode::None && !crate::focus::held() && !crate::strip_club::owns_escort_prompts();
    if !enabled() || !(attracted_by_dance || open_to_offers) || crate::native_ui::is_modal_open()
        || crate::is_scene_active() || crate::flirt::is_in_progress()
    {
        return;
    }
    let ped = candidate.ped;
    if !unsafe { crate::ambient::eligible_locked(Lucia, ped, candidate.handle) } {
        st.ambient.skip(candidate.handle, now);
        tracing::info!("intimacy/ambient: skipped ineligible walk-up handle={:#x}", candidate.handle);
        return;
    }
    st.ambient.started(now, Lucia);
    st.walk_up_handle = Some(candidate.handle);
    st.walk_up_attracted_by_dance = attracted_by_dance;
    st.client_ped = ped;
    st.client_veh = 0;
    st.solicit = SolicitPhase::ClientWalkingToPlayer;
    st.client_entered_phase_ms = now;
    undress::set_protected_escort_entities(ped, 0);
    st.desired_blip_pos = Some((candidate.pos, "Client", false));
    if attracted_by_dance {
        set_desired_objective(st, Some("A ~COLOR_MISSION_SIDE~client~s~ noticed you. Wait for him to walk over."));
        undress::request_toast("CLIENT APPROACHING", "A guy spotted you and is walking over!", 3.5);
    } else {
        set_desired_objective(st, Some("A ~COLOR_MISSION_SIDE~man~s~ is walking over to make you an offer."));
        undress::request_toast("AMBIENT OFFER", "A guy noticed you and is walking over to talk.", 3.5);
    }
    tracing::info!("intimacy/ambient: started walk-up handle={:#x} dance={attracted_by_dance}", candidate.handle);
}

/// Distance to the first curb, given ground heights sampled sideways every `CURB_PROBE_STEP_M`.
fn curb_distance(ground_heights: &[Option<f32>]) -> Option<f32> {
    ground_heights
        .windows(2)
        .position(|pair| matches!(pair, [Some(road), Some(next)] if CURB_HEIGHT_M.contains(&(next - road))))
        .map(|step| step as f32 * CURB_PROBE_STEP_M)
}

fn ground_height(point: Vec3) -> Option<f32> {
    probe_world_ray(
        Vec3::new(point.x, point.y, point.z + 2.0),
        Vec3::new(point.x, point.y, point.z - 3.0),
        WORLD_PROBE_FLAGS_MAP,
    )
    .map(|hit| hit.z)
}

fn curb_distance_beside(lane: Vec3, right: Vec3) -> Option<f32> {
    let ground_heights: [Option<f32>; CURB_PROBE_COUNT] =
        std::array::from_fn(|step| ground_height(lane.add(right.scale(step as f32 * CURB_PROBE_STEP_M))));
    curb_distance(&ground_heights)
}

/// Whether the client's car would block a street if it parked right where it is.
fn is_parking_on_street(st: &EscortState, car_pos: Vec3) -> bool {
    if car_pos.dist_2d(st.ride.spot) > SPOT_ARRIVAL_M {
        return true;
    }
    match st.spot_kind {
        SpotKind::Street => true,
        SpotKind::ParkingRow => entity_basis_and_pos(st.client_veh).is_some_and(|(_, forward, _, _)| {
            curb_distance_beside(car_pos, Vec3::new(forward.y, -forward.x, 0.0)).is_some()
        }),
        SpotKind::Alley => false,
    }
}

/// Free place at the right side of the road ahead of `car`, as near the player as possible.
/// Falls back to the car's own lane when parked cars take up the whole side.
fn find_pull_over_point(car: usize, player_pos: Vec3) -> Option<Vec3> {
    let (_, forward, _, car_pos) = entity_basis_and_pos(car)?;
    let right = Vec3::new(forward.y, -forward.x, 0.0);
    let mut other_cars = Vec::new();
    for_each_live_vehicle(|veh, pos| {
        if veh != car {
            other_cars.push(pos);
        }
    });
    let lane_ahead = |ahead_m: f32| car_pos.add(forward.scale(ahead_m));
    PULL_OVER_AHEAD_M
        .into_iter()
        .map(|ahead_m| {
            let lane = lane_ahead(ahead_m);
            let shift_m = curb_distance_beside(lane, right)
                .map_or(PULL_OVER_DEFAULT_SHIFT_M, |curb_m| (curb_m - CAR_CENTER_TO_CURB_M).max(0.0));
            lane.add(right.scale(shift_m))
        })
        .filter(|point| {
            let blocked_by_car = other_cars.iter().any(|other| {
                let offset = other.sub(*point);
                offset.dot(forward).abs() < PULL_OVER_CLEARANCE_AHEAD_M
                    && offset.dot(right).abs() < PULL_OVER_CLEARANCE_SIDE_M
                    && offset.z.abs() < PULL_OVER_CLEARANCE_AHEAD_M
            });
            !blocked_by_car && point.dist_2d(player_pos) >= PULL_OVER_PLAYER_CLEARANCE_M
        })
        .min_by(|a, b| a.dist_2d(player_pos).total_cmp(&b.dist_2d(player_pos)))
        .or_else(|| Some(lane_ahead(PULL_OVER_AHEAD_M[0])))
        .map(|point| Vec3::new(point.x, point.y, ground_height(point).unwrap_or(point.z)))
}

/// Where a car driving straight on is side by side with the player, if it gets close enough to her.
fn passing_point(car_pos: Vec3, car_forward: Vec3, player_pos: Vec3) -> Option<Vec3> {
    let heading_len = car_forward.x.hypot(car_forward.y);
    if heading_len < 0.01 {
        return None;
    }
    let heading = Vec3::new(car_forward.x / heading_len, car_forward.y / heading_len, 0.0);
    let ahead_m = heading.dot(player_pos.sub(car_pos));
    let point = car_pos.add(heading.scale(ahead_m));
    (ahead_m > 0.0 && point.dist_2d(player_pos) <= CLIENT_SIDE_RANGE_M).then_some(point)
}

/// The ped's own vehicle lookup can miss someone sitting in a car, so the seats of the cars next to him count too.
pub(crate) fn is_on_foot(ped: usize, ped_pos: Vec3) -> bool {
    let mut seated = ped_current_vehicle(ped).is_some();
    for_each_live_vehicle(|car, car_pos| {
        seated = seated || (car_pos.dist_2d(ped_pos) <= 5.0 && peds_in_car(car).any(|occupant| occupant == ped));
    });
    !seated
}

/// A man on foot around Lucia who may walk up to her while she dances.
fn find_pedestrian_client(
    st: &mut EscortState,
    player: usize,
    player_pos: Vec3,
    now_ms: u64,
) -> Option<crate::ambient::Candidate> {
    let EscortState { ambient, ambient_declined_peds, .. } = st;
    ambient.find_candidate(
        now_ms,
        crate::rva::ActiveProtagonist::Lucia,
        player,
        player_pos,
        PEDESTRIAN_SCAN_RANGE_M,
        PEDESTRIAN_SCAN_HEIGHT_M,
        ambient_declined_peds,
    )
}

/// Whether the client died or despawned, or a driver's car did.
fn is_client_lost(st: &EscortState) -> bool {
    !is_ped_live(st.client_ped)
        || is_ped_dead_or_dying(st.client_ped)
        || (st.walk_up_handle.is_none() && !is_vehicle_live(st.client_veh))
}

fn begin_soliciting(st: &mut EscortState, source: ClientSource, now_ms: u64) {
    st.client_source = source;
    resume_soliciting(st, now_ms);
    if st.solicit != SolicitPhase::Soliciting {
        return;
    }
    undress::request_toast(
        "LOOKING FOR CLIENTS",
        "Keep twerking to attract a client. Stripping helps you get noticed faster.",
        3.5,
    );
    tracing::info!("intimacy[escort]: soliciting (source={source:?})");
}

/// Looks for the next client if Lucia is still dancing.
fn resume_soliciting(st: &mut EscortState, now_ms: u64) {
    if st.dance_mode == DanceMode::StreetTwerk && SOLICIT_ENABLED.load(Ordering::Relaxed) {
        st.start_soliciting(now_ms);
        set_desired_objective(st, Some("Dance to attract a ~COLOR_MISSION_SIDE~client~s~."));
    } else {
        st.solicit = SolicitPhase::Idle;
        set_desired_objective(st, None);
    }
}

fn reset_car_tracking(st: &mut EscortState, car_pos: Vec3, now_ms: u64) {
    st.last_car_pos = car_pos;
    st.last_car_check_ms = now_ms;
    st.car_still_since_ms = 0;
}

/// Samples the client car's speed and remembers since when it has been standing still.
fn track_car_stillness(st: &mut EscortState, car_pos: Vec3, still_speed_mps: f32, now_ms: u64) {
    let since_ms = now_ms.saturating_sub(st.last_car_check_ms);
    if since_ms < 250 {
        return;
    }
    let speed = car_pos.dist(st.last_car_pos) / (since_ms as f32 / 1000.0);
    st.last_car_pos = car_pos;
    st.last_car_check_ms = now_ms;
    if speed > still_speed_mps {
        st.car_still_since_ms = 0;
    } else if st.car_still_since_ms == 0 {
        st.car_still_since_ms = now_ms;
    }
}

fn is_car_still_for(st: &EscortState, duration_ms: u64, now_ms: u64) -> bool {
    st.car_still_since_ms != 0 && now_ms.saturating_sub(st.car_still_since_ms) >= duration_ms
}

/// The ped's own vehicle lookup can miss a driver who is still in his seat, so the seat counts too.
fn is_client_in_car(client: usize, car: usize) -> bool {
    ped_current_vehicle(client) == Some(car) || find_vehicle_front_occupants(car).0 == Some(client)
}

fn is_player_in_client_car(player: usize, car: usize) -> bool {
    car != 0 && (ped_current_vehicle(player) == Some(car) || find_vehicle_front_occupants(car).1 == Some(player))
}

fn is_pulling_over(st: &EscortState) -> bool {
    st.solicit == SolicitPhase::PullingOver || (st.solicit == SolicitPhase::Parking && st.pulling_over_to_park)
}

/// Sends the client to a free place at the side of the road.
fn aim_pull_over(st: &mut EscortState, player_pos: Vec3, car_pos: Vec3) {
    st.pullup_pos = find_pull_over_point(st.client_veh, player_pos).unwrap_or(car_pos);
    st.pull_over_closest_m = f32::MAX;
    st.last_drive_cmd_ms = 0;
    tracing::info!(
        "intimacy[escort]: client pulling over at dist={:.1}m from ({:.1},{:.1},{:.1}) to ({:.1},{:.1},{:.1})",
        player_pos.dist_2d(car_pos),
        car_pos.x, car_pos.y, car_pos.z,
        st.pullup_pos.x, st.pullup_pos.y, st.pullup_pos.z,
    );
}

/// Whether Lucia is next to the waiting client. Next to a driver the game keeps `[Y]` to enter his car,
/// so talking to him also takes the focus button.
fn is_talking_to_client(st: &EscortState, player_pos: Vec3) -> bool {
    st.solicit == SolicitPhase::ClientWaiting
        && (st.walk_up_handle.is_some() || crate::focus::held())
        && [st.client_ped, st.client_veh].into_iter().any(|entity| {
            entity_world_pos(entity).is_some_and(|pos| player_pos.dist_2d(pos) <= CLIENT_TALK_DISTANCE_M)
        })
}

fn begin_client_wait(st: &mut EscortState, now_ms: u64) {
    st.solicit = SolicitPhase::ClientWaiting;
    st.client_entered_phase_ms = now_ms;
    st.client_car_hold = None;
    let (objective, hint) = if st.walk_up_handle.is_some() {
        (
            "Talk to the ~COLOR_MISSION_SIDE~client~s~ to negotiate.",
            "Press [Y/E] to negotiate, or [X/G] to wave him off.",
        )
    } else {
        (
            "Walk up to the ~COLOR_MISSION_SIDE~client~s~'s car and hold [LT / RMB] to talk to him.",
            "Hold [LT / RMB] next to his car, then press [X/G] to negotiate or [B] to wave him off.",
        )
    };
    set_desired_objective(st, Some(objective));
    undress::request_toast("CLIENT READY", hint, 5.0);
}

/// Keeps the client parked with the game's Taxi/RydeMe passenger-boarding protection, so Lucia gets in
/// beside him instead of stealing the car. All doors stay `CARLOCK_UNLOCKED (1)`: `door 0 = 2` would let
/// `classic-mode` turn it into the stealable `door_lock = 7`.
unsafe fn hold_client_car_locked(st: &mut EscortState, client: usize, car: usize, now_ms: u64) {
    if !st.driver_door_locked {
        st.driver_door_locked = true;
        st.taxi_ride_flags_applied = true;
        unsafe {
            let _ = set_vehicle_lock_flag_locked(car, 44, true);
            let _ = set_vehicle_exclusive_driver_locked(car, Some(client), 0);
            for door in 0..4 {
                let _ = set_vehicle_individual_door_lock_locked(car, door, 1);
            }
            let _ = set_ped_config_flag_locked(client, 180, true);
            if let Some(player) = local_player_ped() {
                let _ = set_ped_config_flag_locked(player, 539, true);
                let _ = set_ped_passenger_opt_locked(player, 3, true, 1);
            }
        }
    }
    let rolling = st.car_still_since_ms == 0 && now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_000;
    if st.client_car_hold.is_some() && !rolling {
        return;
    }
    let Some(car_pos) = entity_world_pos(car) else { return };
    let (hold_pos, hold_yaw) = *st.client_car_hold.get_or_insert((car_pos, entity_yaw(car)));
    st.last_drive_cmd_ms = now_ms;
    unsafe { task_vehicle_park_locked(client, car, hold_pos, hold_yaw, PARK_IN_PLACE, 90.0, true) };
    tracing::info!("intimacy[escort]: holding client car={car:#x} parked (rolling={rolling})");
}

/// Keeps a client on foot in Lucia's native `CPedGroup`, so he walks up to her and follows her around naturally.
unsafe fn follow_player_on_foot_locked(st: &mut EscortState, client: usize, player: usize, now_ms: u64) {
    if st.last_group_check_ms != 0 && now_ms.saturating_sub(st.last_group_check_ms) < 1_500 {
        return;
    }
    st.last_group_check_ms = now_ms;
    unsafe {
        if let Some(group) = crate::bootycall::resolve_player_group_locked(player).0 {
            if !is_ped_in_group_of_locked(client, &group, false) {
                let _ = set_group_separation_range_locked(&group, 40.0);
                let _ = set_group_formation_locked(&group, 0);
                let _ = set_ped_as_group_member_locked(client, &group);
                let _ = set_ped_never_leaves_group_locked(client, &group, true);
                tracing::info!("intimacy[escort]: joined client={client:#x} to Lucia CPedGroup (following on foot)");
            }
        } else if let (Some(player_pos), Some(client_pos)) = (entity_world_pos(player), entity_world_pos(client)) {
            if player_pos.dist_2d(client_pos) > 3.5 {
                let to_player = player_pos.sub(client_pos);
                let yaw = (-to_player.x).atan2(to_player.y);
                let _ = task_follow_nav_mesh_to_coord_locked(client, player_pos, 1.25, 15_000, 1.8, yaw);
            }
        }
    }
}

/// The client follows Lucia on foot until she picks a place.
fn lead_client_on_foot(st: &mut EscortState) {
    st.spot_walked_out = true;
    st.spot_primary_target = None;
    st.spot_secondary_target = None;
    st.client_exited_car_cmd_sent = false;
    st.last_group_check_ms = 0;
    set_desired_objective(
        st,
        Some("Lead the ~COLOR_MISSION_SIDE~client~s~ to a spot you like and start there."),
    );
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn begin_parking(st: &mut EscortState, now_ms: u64) {
    st.solicit = SolicitPhase::Parking;
    st.pulling_over_to_park = false;
    st.client_entered_phase_ms = now_ms;
    st.last_drive_cmd_ms = 0;
    st.car_still_since_ms = 0;
    set_desired_objective(st, Some("Parking for your session..."));
}

/// Sends the client to a new secluded spot, away from the one he got stuck on the way to, if any.
fn start_ride(st: &mut EscortState, now_ms: u64) {
    let Some((_, car_forward, _, car_pos)) = entity_basis_and_pos(st.client_veh) else { return };
    let spot = pick_secluded_spot(car_pos, car_forward, st.client_veh, st.rejected_spot);
    tracing::info!(
        "intimacy[escort]: picked spot ({:.1},{:.1},{:.1}) kind={:?} dist={:.0}m",
        spot.pos.x,
        spot.pos.y,
        spot.pos.z,
        spot.kind,
        car_pos.dist_2d(spot.pos),
    );
    st.ride = RideProgress::start(spot.pos, car_pos, now_ms);
    st.spot_kind = spot.kind;
    st.last_drive_cmd_ms = 0;
    reset_car_tracking(st, car_pos, now_ms);
    st.desired_blip_pos = Some((spot.pos, SPOT_LABEL, true));
}

fn queue_move_anim(st: &mut EscortState, now_ms: u64) {
    let bank = match st.dance_mode {
        DanceMode::Pole { .. } => POLE_MOVES,
        DanceMode::StreetTwerk => TWERK_MOVES,
        DanceMode::None => return,
    };
    if bank.is_empty() {
        return;
    }
    let idx = st.move_idx % bank.len();
    let mv = bank[idx];
    st.anim_req = Some(AnimRequest {
        dict_hash: mv.resolved_dict_hash(),
        clip_hash: joaat32(mv.clip),
        label: mv.label,
        dict_name: mv.dict,
        clip_name: mv.clip,
        looping: mv.looping,
        requested_ms: now_ms,
        dispatched_ms: 0,
        dict_requested: false,
        dict_loaded: false,
        dispatched: false,
        attempts_remaining: bank.len(),
    });
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

fn set_desired_prompts(
    st: &mut EscortState,
    primary: Option<&'static str>,
    secondary: Option<&'static str>,
    cancel: Option<&'static str>,
) {
    if st.prompt_primary != primary || st.prompt_secondary != secondary || st.prompt_cancel != cancel {
        st.prompt_primary = primary;
        st.prompt_secondary = secondary;
        st.prompt_cancel = cancel;
        st.prompts_dirty = true;
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

fn set_desired_objective(st: &mut EscortState, text: Option<&str>) {
    match text {
        Some(t) => {
            if st.desired_objective.as_deref() != Some(t) {
                st.desired_objective = Some(t.to_owned());
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
        None => {
            if st.desired_objective.is_some() || !st.last_objective_sent.is_empty() {
                st.desired_objective = None;
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
    }
}

/// Probes overhead ceiling/canopy height and horizontal wall clearance behind `focus` along
/// `back_xy` for the Pole Third-Person Camera Guard, stepping cleanly past the active brass pole
/// and any neighboring club stage poles so thin poles never cause false camera zoom-in.
fn probe_pole_cam_clearance(
    pole_pos: Vec3,
    floor_z: f32,
    focus: Vec3,
    back_xy: Vec3,
    desired_dist: f32,
) -> (f32, f32) {
    // 1) Measure real overhead ceiling/canopy height using 4 points offset 0.85m around the pole
    // (avoiding the brass pole cylinder itself) plus a point 1.60m back along the camera line.
    let mut ceiling_z = floor_z + 4.80;
    let probe_pts = [
        (pole_pos.x + 0.85, pole_pos.y),
        (pole_pos.x - 0.85, pole_pos.y),
        (pole_pos.x, pole_pos.y + 0.85),
        (pole_pos.x, pole_pos.y - 0.85),
        (focus.x + back_xy.x * 1.60, focus.y + back_xy.y * 1.60),
    ];
    for (px, py) in probe_pts {
        if let Some(hit) = probe_world_ray(
            Vec3::new(px, py, floor_z + 1.15),
            Vec3::new(px, py, floor_z + 7.50),
            WORLD_PROBE_FLAGS_MAP_AND_PROPS,
        ) {
            if hit.z >= floor_z + 2.05 && hit.z < ceiling_z {
                ceiling_z = hit.z;
            }
        }
    }

    // 2) Measure real wall clearance along `back_xy`, starting 0.45m past `focus` and stepping
    // past any thin brass pole cylinder (active pole + neighboring Jack of Hearts stage poles).
    let stage_poles = crate::strip_club::captured_stage_poles();
    let probe_z = (focus.z + 0.25).clamp(floor_z + 0.65, (ceiling_z - 0.35).max(floor_z + 1.15));
    let mut t_start = 0.45f32;
    let max_t = desired_dist + 0.32;
    let mut wall_dist = desired_dist;
    for _ in 0..3 {
        if t_start >= max_t - 0.10 {
            break;
        }
        let s = Vec3::new(focus.x + back_xy.x * t_start, focus.y + back_xy.y * t_start, probe_z);
        let e = Vec3::new(focus.x + back_xy.x * max_t, focus.y + back_xy.y * max_t, probe_z);
        let Some(hit) = probe_world_ray(s, e, WORLD_PROBE_FLAGS_MAP_AND_PROPS) else {
            break;
        };
        let hit_t = ((hit.x - focus.x) * back_xy.x + (hit.y - focus.y) * back_xy.y).max(t_start);
        let is_brass_pole = hit.dist_2d(pole_pos) <= 0.26
            || stage_poles.iter().any(|sp| hit.dist_2d(*sp) <= 0.26)
            || crate::strip_club::JACK_OF_HEARTS_STAGE_POLES
                .iter()
                .any(|sp| hit.dist_2d(*sp) <= 0.26);
        if is_brass_pole {
            t_start = hit_t + 0.28;
            continue;
        }
        let max_w = desired_dist.max(1.15);
        wall_dist = (hit_t - 0.28).clamp(1.15, max_w);
        break;
    }

    (ceiling_z, wall_dist)
}

fn stop_dance_inner(st: &mut EscortState, restore_outfit: bool) {
    if st.solicit == SolicitPhase::ChoosingClientSource {
        crate::native_ui::dismiss_kitchen_choice_modal();
    }
    POLE_CAM_ACTIVE.store(false, Ordering::Release);
    let prev_mode = st.dance_mode;
    if prev_mode != DanceMode::None {
        st.dance_mode = DanceMode::None;
        st.anim_req = None;
        st.pending_pole_renudge_at_ms = 0;
        st.pole_ground_next_ms = 0;
        st.pole_ground_samples_left = 0;
        st.pole_cam_last_probe_ms = 0;
        st.pole_cam_initialized = false;
        st.pole_cam_delta_yaw = 0.0;
        st.pole_cam_delta_pitch = 0.0;
        st.pole_cam_delta_dist = 0.0;
        if st.pole_cam_id >= 0 || st.pole_cam_rendering {
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        if let Some(prev_anim) = st.active_anim.take() {
            st.pending_stop_anim = Some(prev_anim);
        }
        st.pending_clear_player_tasks = true;
        // Pole moves set `ANIM_FLAG_NOT_INTERRUPTABLE | ANIM_FLAG_OVERRIDE_PHYSICS` so they need
        // `CLEAR_PED_TASKS_IMMEDIATELY` at the safe `tid == 0` barrier; Street Twerk uses a normal
        // interruptable looping clip so `STOP_ANIM_TASK` + real `TASK::CLEAR_PED_TASKS` (`0x044F_74C0`)
        // blends back to idle cleanly without calling `aiTaskTree::DeleteTask`.
        st.pending_clear_force_idle = matches!(prev_mode, DanceMode::Pole { .. });
        if let DanceMode::Pole { pole_pos, exit_pos, exit_yaw, .. } = prev_mode {
            st.pending_pole_exit = Some((pole_pos, exit_pos, exit_yaw));
        }
        HAS_TID0_WORK.store(true, Ordering::Release);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
    sync_active_atomic(st);
    if restore_outfit && st.solo_outfit != SoloOutfitStage::Clothed {
        st.solo_outfit = SoloOutfitStage::Clothed;
        undress::request_restore_all();
    }
}

fn release_client_inner(st: &mut EscortState, add_cooldown: bool, now_ms: u64) {
    let ped = st.client_ped;
    let veh = st.client_veh;
    let is_walk_up_lost = walk_up_lost(st);
    st.client_ped = 0;
    st.client_veh = 0;
    st.client_was_spawned = false;
    st.client_configured = false;
    st.client_exited_car_cmd_sent = false;
    if st.taxi_ride_flags_applied {
        st.pending_clear_player_ride_flags = true;
    }
    st.taxi_ride_flags_applied = false;
    st.driver_door_locked = false;
    st.client_enter_task_active = false;
    st.player_enter_task_active = false;
    st.pending_player_board_car = false;
    st.park_early_requested = false;
    st.spot_walked_out = false;
    st.spot_primary_target = None;
    st.spot_secondary_target = None;
    st.last_group_check_ms = 0;
    st.pending_launch_scene = None;
    st.pending_walk_up = None;
    st.walk_up_launch_ready = false;
    st.both_seated_since_ms = 0;
    st.player_out_of_car_since_ms = 0;
    st.spawn_target_veh = 0;
    st.spawn_look_checked = false;
    st.spawn_look12 = None;
    st.spawn_look_wait_ms = 0;
    if st.spawn_model_req.is_some() {
        st.pending_release_model_req = true;
    }
    st.desired_blip_pos = None;
    st.blip_wants_route = false;
    undress::clear_protected_escort_entities();
    if add_cooldown && veh != 0 {
        st.declined_vehs.retain(|&(_, until)| now_ms < until);
        st.declined_vehs.push((veh, now_ms.saturating_add(60_000)));
    }
    if ped != 0 {
        LAST_CLIENT_HANDLE.store(entity_handle(ped).unwrap_or(0), Ordering::Release);
    }
    // The game may already have given a lost man's slot to someone else.
    if ped != 0 && !is_walk_up_lost {
        st.pending_dismiss_client = Some((ped, veh));
        let parked = matches!(
            st.solicit,
            SolicitPhase::ClientWaiting | SolicitPhase::Negotiating | SolicitPhase::AtSecludedSpot
        );
        st.player_exit_deadline_ms = if parked { now_ms.saturating_add(PLAYER_EXIT_LIMIT_MS) } else { 0 };
        st.player_exit_requested = false;
    }
    if add_cooldown && let Some(handle) = st.walk_up_handle.or_else(|| entity_handle(ped)) {
        st.ambient_declined_peds.record(handle, now_ms);
    }
    if let Some(handle) = st.walk_up_handle.take() {
        if st.solicit == SolicitPhase::Negotiating {
            crate::native_ui::cancel_offer_modal(true);
        }
        if add_cooldown {
            st.ambient.defer(now_ms, 45_000);
        }
        tracing::info!("intimacy/ambient: released walk-up handle={handle:#x} phase={:?}", st.solicit);
    }
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

/// Returns `Some((pole_pos, floor_z, move_idx, outfit_stage))` while Lucia is actively dancing on a pole.
/// `outfit_stage`: `0` = Clothed/Shift, `1` = TopOff, `2` = FullNude.
pub fn is_pole_dancing() -> Option<(Vec3, f32, usize, u8)> {
    let st = STATE.lock().ok()?;
    if let DanceMode::Pole { pole_pos, floor_z, .. } = st.dance_mode {
        let stage = match st.solo_outfit {
            SoloOutfitStage::Clothed => 0,
            SoloOutfitStage::TopOff => 1,
            SoloOutfitStage::FullNude => 2,
        };
        Some((pole_pos, floor_z, st.move_idx, stage))
    } else {
        None
    }
}

/// Returns `Some((player_pos, floor_z, move_idx, outfit_stage))` while Lucia is actively doing a
/// floor/twerk dance (`DanceMode::StreetTwerk`), used for Private Apartment Twerk & Strip Shows
/// when no stripper pole is present (or when Lucia prefers twerking for a paying client).
pub fn is_floor_dancing() -> Option<(Vec3, f32, usize, u8)> {
    let st = STATE.lock().ok()?;
    if st.dance_mode != DanceMode::StreetTwerk {
        return None;
    }
    let player = local_player_ped()?;
    let ppos = entity_world_pos(player)?;
    let floor_z = ppos.z - PED_STANDING_HALF_HEIGHT;
    let stage = match st.solo_outfit {
        SoloOutfitStage::Clothed => 0,
        SoloOutfitStage::TopOff => 1,
        SoloOutfitStage::FullNude => 2,
    };
    Some((ppos, floor_z, st.move_idx, stage))
}

/// Starts a private floor/twerk & strip dance show for an active paying incall client (works in
/// any apartment or house, with or without a stripper pole, without triggering street solicitation).
pub fn request_start_client_floor_dance() -> bool {
    let Some(player) = local_player_ped() else {
        return false;
    };
    if !is_lucia_ped(player)
        || is_ped_dead_or_dying(player)
        || ped_current_vehicle(player).is_some()
        || !crate::bootycall::is_paying_client_active_fast()
    {
        return false;
    }
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    if st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle {
        return false;
    }
    st.dance_mode = DanceMode::StreetTwerk;
    st.move_idx = 0;
    queue_move_anim(&mut st, now);
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    undress::request_toast(
        "PRIVATE DANCE SHOW",
        "Dancing for your client! [Y/E] Next Dance, [X/G] Strip, [B] Finish & Collect Cash",
        4.0,
    );
    tracing::info!("intimacy[dance]: started Private Floor/Twerk Show for paying incall client");
    true
}

/// Live gamepad / positioning nudge for an active pole dance (`RB + Sticks / D-Pad` and `RB + L3`
/// reset). Applies world-space XY/Z offset and yaw rotation around the pole, preserving the offset
/// when cycling pole moves. Returns `true` if a pole dance was active and updated.
pub fn nudge_active_pole_dance(dxyz_world: Vec3, dyaw: f32, reset: bool) -> bool {
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    let move_idx = st.move_idx;
    let DanceMode::Pole {
        pole_pos,
        floor_z,
        ref mut stand_pos,
        stand_yaw,
        ref mut nudge_pos,
        ref mut nudge_yaw,
        ..
    } = st.dance_mode
    else {
        return false;
    };
    if reset {
        *nudge_pos = Vec3::ZERO;
        *nudge_yaw = 0.0;
    } else {
        nudge_pos.x = (nudge_pos.x + dxyz_world.x).clamp(-1.5, 1.5);
        nudge_pos.y = (nudge_pos.y + dxyz_world.y).clamp(-1.5, 1.5);
        nudge_pos.z = (nudge_pos.z + dxyz_world.z).clamp(-0.85, 0.85);
        let ny = *nudge_yaw + dyaw;
        *nudge_yaw = ny.sin().atan2(ny.cos());
    }
    let ey = stand_yaw + *nudge_yaw;
    let eff_yaw = ey.sin().atan2(ey.cos());
    let mv = POLE_MOVES[move_idx % POLE_MOVES.len()];
    *stand_pos = compute_pole_move_anchor(
        pole_pos,
        floor_z,
        eff_yaw,
        mv.grip_right,
        mv.grip_fwd,
        mv.base_z_offset,
    )
    .add(*nudge_pos);
    let now = crate::now_ms();
    st.pending_pole_renudge_at_ms = if reset { now } else { now.saturating_add(140) };
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    true
}

/// True when Lucia is currently standing within interaction range of a real stripper pole.
pub fn is_near_pole() -> bool {
    STATE.lock().is_ok_and(|st| st.nearby_pole.is_some())
}

/// True when `escort.rs` is actively running a pole dance, street twerk, or street client loop.
pub fn is_active_dance_or_solicit() -> bool {
    STATE
        .lock()
        .is_ok_and(|st| st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle)
}

/// Starts dancing on the currently detected nearby stripper pole (called by `strip_club.rs` when
/// it owns the indoor club prompts and the player presses `[Y/E] Perform on Stage Pole`).
pub fn request_start_nearby_pole_dance() -> bool {
    let Some(player) = local_player_ped() else {
        return false;
    };
    let Some(ppos) = entity_world_pos(player) else {
        return false;
    };
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else {
        return false;
    };
    if st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle {
        return false;
    }
    let Some(pole) = st.nearby_pole else {
        return false;
    };
    let mv0 = POLE_MOVES[0];
    let (stand_pos, stand_yaw, exit_pos, exit_yaw) =
        compute_pole_transforms_live(pole.world_pos, pole.floor_z, ppos, mv0);
    st.dance_mode = DanceMode::Pole {
        pole_pos: pole.world_pos,
        floor_z: pole.floor_z,
        stand_pos,
        stand_yaw,
        nudge_pos: Vec3::ZERO,
        nudge_yaw: 0.0,
        exit_pos,
        exit_yaw,
        locked_ped: player,
        started_ms: now,
    };
    st.move_idx = 0;
    st.pending_pole_exit = None;
    st.pending_pole_renudge_at_ms = 0;
    st.pending_clear_player_tasks = true;
    st.pending_clear_force_idle = false;
    queue_move_anim(&mut st, now);
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
    undress::request_toast(
        "STRIPPER POLE",
        "Dancing on the pole! [Y/E] Next Move, [X/G] Strip, [B] Stop | RB+Sticks: Move",
        3.5,
    );
    tracing::info!(
        "intimacy[pole]: started native Pole Dance via club prompt at pole_center=({:.3},{:.3},{:.3}) floor_z={:.3} yaw={:.2}",
        pole.world_pos.x,
        pole.world_pos.y,
        pole.world_pos.z,
        pole.floor_z,
        stand_yaw
    );
    true
}

/// Cleanly stops an active pole dance without restoring street clothes (used when strip club shift aborts).
#[allow(dead_code)]
pub fn request_stop_pole_dance(restore_outfit: bool) {
    let Ok(mut st) = STATE.lock() else { return };
    if matches!(st.dance_mode, DanceMode::Pole { .. }) {
        stop_dance_inner(&mut st, restore_outfit);
    }
}

/// Aborts any active dance or street solicitation cleanly (e.g. switch toggled off or protagonist switched).
pub fn request_abort(reason: &str) {
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else { return };
    st.pending_walk_up = None;
    let had_pole = st.nearby_pole.take().is_some();
    NEAR_POLE_FAST.store(false, Ordering::Release);
    let had_prompts =
        st.prompt_primary.is_some() || st.prompt_secondary.is_some() || st.prompt_cancel.is_some();
    if st.dance_mode == DanceMode::None && st.solicit == SolicitPhase::Idle {
        if had_pole || had_prompts {
            set_desired_prompts(&mut st, None, None, None);
            crate::prompt::reset_escort_latches();
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
        return;
    }
    tracing::info!("intimacy[escort]: aborting ({reason})");
    stop_dance_inner(&mut st, true);
    release_client_inner(&mut st, false, now);
    st.solicit = SolicitPhase::Idle;
    sync_active_atomic(&st);
    set_desired_objective(&mut st, None);
    set_desired_prompts(&mut st, None, None, None);
    crate::prompt::reset_escort_latches();
}

/// Tells the dance that a scene or the strip club put Lucia's clothes back on.
/// Takes no lock, so it is safe to call while holding `strip_club::STATE`.
pub fn notify_outfit_restored() {
    OUTFIT_RESTORED.store(true, Ordering::Release);
}

/// Called by `lib.rs::stop_scene` when a VISF scene ends. If we were running a Street Escort car sex
/// session, credits the agreed cash payout into Lucia's real Wallet and sends the client on his way!
pub fn on_scene_stopped(user_exit: bool) {
    let now = crate::now_ms();
    let Ok(mut st) = STATE.lock() else { return };
    if st.solicit != SolicitPhase::InScene {
        return;
    }
    let elapsed_ms = now.saturating_sub(st.client_entered_phase_ms);
    if !user_exit && elapsed_ms < 1_500 {
        tracing::warn!(
            "intimacy[escort]: car sex scene aborted early after {elapsed_ms}ms (user_exit=false) -> releasing cleanly without payout"
        );
        release_client_inner(&mut st, false, now);
        st.solicit = SolicitPhase::Idle;
        set_desired_objective(&mut st, None);
        set_desired_prompts(&mut st, None, None, None);
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
        return;
    }
    let rate = st.agreed_rate_usd;
    tracing::info!(
        "intimacy[escort]: car sex scene finished (user_exit={user_exit}, elapsed={elapsed_ms}ms) -> crediting +${rate} real Wallet cash"
    );
    st.pending_payout_usd = rate;
    st.solicit = SolicitPhase::PayoutAndDismiss;
    st.client_entered_phase_ms = now;
    set_desired_objective(&mut st, None);
    set_desired_prompts(&mut st, None, None, None);
    HAS_SCRIPT_WORK.store(true, Ordering::Release);
}

// ============================================================================
// Frame Tick (Runs from `lib.rs::tick_frame` — Input + State Machine)
// ============================================================================

/// Runs once per frame from `lib.rs::tick_frame`.
/// `twerk_toggle_pressed`: `true` when the player pressed `T` (KB) or `LB + D-Pad Down` (Controller).
pub fn tick_frame(
    game_foreground: bool,
    game_paused: bool,
    scene_active: bool,
    twerk_toggle_pressed: bool,
) {
    let now = crate::now_ms();

    if !ENABLED.load(Ordering::Relaxed) || scene_active {
        // Hide prompts while a VISF scene is playing or mod disabled.
        if let Ok(mut st) = STATE.lock() {
            st.pending_walk_up = None;
            if scene_active && st.walk_up_handle.is_some() && st.solicit != SolicitPhase::InScene {
                cancel_walk_up(&mut st, now);
            }
            if !ENABLED.load(Ordering::Relaxed)
                && (st.dance_mode != DanceMode::None || st.solicit != SolicitPhase::Idle)
            {
                stop_dance_inner(&mut st, true);
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            }
            set_desired_prompts(&mut st, None, None, None);
        }
        return;
    }

    let Some(player) = local_player_ped() else {
        return;
    };
    if !is_lucia_ped(player) || is_ped_dead_or_dying(player) {
        request_abort("not playing as Lucia/female cast or ped dead");
        return;
    }
    let Some(ppos) = entity_world_pos(player) else {
        return;
    };
    let in_veh = ped_current_vehicle(player);
    let companion_active = crate::bootycall::active_companion_ped().is_some();
    let paying_client_active = companion_active && crate::bootycall::is_paying_client_active_fast();

    if let Ok(mut st) = STATE.lock()
        && st.walk_up_handle.is_some()
        && !matches!(st.solicit, SolicitPhase::InScene | SolicitPhase::PayoutAndDismiss)
        && (walk_up_lost(&st) || !crate::ambient::free_roam() || in_veh.is_some()
            || !(st.walk_up_attracted_by_dance || crate::ambient::enabled())
            || companion_active || is_cellphone_active())
    {
        cancel_walk_up(&mut st, now);
    }

    // Handle native Street Escort negotiation modal result first (even while modal is closing).
    if let Some(choice) = crate::native_ui::take_street_escort_choice() {
        if let Ok(mut st) = STATE.lock() {
            if st.solicit == SolicitPhase::Negotiating {
                match choice {
                    KitchenChoice::Bikini | KitchenChoice::Nude => {
                        let naked = choice == KitchenChoice::Nude;
                        let rate = if naked { RATE_NAKED_USD } else { RATE_KEEP_OUTFIT_USD };
                        st.agreed_naked = naked;
                        st.agreed_rate_usd = rate;
                        // Stop twerking cleanly (keep outfit if they already stripped; restore on scene exit).
                        stop_dance_inner(&mut st, false);
                        st.client_entered_phase_ms = now;
                        st.last_drive_cmd_ms = 0;
                        st.client_enter_task_active = false;
                        st.player_enter_task_active = false;
                        st.both_seated_since_ms = 0;
                        st.player_out_of_car_since_ms = 0;
                        st.pending_player_board_car = false;
                        st.solicit = accepted_client_phase(st.walk_up_handle.is_some());
                        let next_step = if st.solicit == SolicitPhase::FollowToCar {
                            set_desired_objective(
                                &mut st,
                                Some("Press [Y/E] next to the ~COLOR_MISSION_SIDE~client~s~'s car to get in."),
                            );
                            "Get in his car!"
                        } else {
                            lead_client_on_foot(&mut st);
                            "He's following you - find a quiet spot!"
                        };
                        undress::request_toast(
                            "STREET CLIENT",
                            &format!(
                                "Deal agreed (${rate}, {}). {next_step}",
                                if naked { "Naked" } else { "Keep Outfit" }
                            ),
                            4.0,
                        );
                        tracing::info!(
                            "intimacy[escort]: deal accepted (rate=${rate}, naked={naked}, client={:#x}, veh={:#x}) -> {:?}",
                            st.client_ped,
                            st.client_veh,
                            st.solicit,
                        );
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    }
                    KitchenChoice::Decline => {
                        tracing::info!("intimacy[escort]: player waved off client in modal");
                        release_client_inner(&mut st, true, now);
                        resume_soliciting(&mut st, now);
                    }
                }
            }
        }
    }

    // A flirt owns the `[Y]` input until it ends, so dance prompts wait for it.
    if crate::flirt::is_in_progress() {
        if twerk_toggle_pressed {
            show_on_a_date_notice();
        }
        if let Ok(mut st) = STATE.lock() {
            set_desired_prompts(&mut st, None, None, None);
        }
        return;
    }

    if !game_foreground || game_paused || crate::native_ui::is_modal_open() {
        crate::prompt::reset_escort_latches();
        return;
    }

    // Check if an escort scene launch was requested (car seat, truck bed, hood/trunk/side, wall, or public).
    let launch_req: Option<(usize, usize, bool, Option<FurnitureTarget>)> = {
        if let Ok(mut st) = STATE.lock() {
            if st.walk_up_handle.is_some() && st.pending_launch_scene.is_some() {
                if !st.walk_up_launch_ready || walk_up_lost(&st) || !crate::ambient::free_roam() {
                    return;
                }
                st.walk_up_launch_ready = false;
            }
            st.pending_launch_scene
                .take()
                .map(|target| (st.client_ped, st.client_veh, st.agreed_naked, target))
        } else {
            None
        }
    };
    if let Some((c_ped, c_veh, naked, target)) = launch_req {
        if crate::start_escort_scene(c_ped, c_veh, naked, target) {
            if let Ok(mut st) = STATE.lock() {
                st.solicit = SolicitPhase::InScene;
                st.client_entered_phase_ms = now;
                st.spot_primary_target = None;
                st.spot_secondary_target = None;
                set_desired_objective(&mut st, None);
                set_desired_prompts(&mut st, None, None, None);
                st.desired_blip_pos = None;
                st.blip_wants_route = false;
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
            return;
        } else {
            tracing::warn!("intimacy[escort]: start_escort_scene failed -> staying at secluded spot");
        }
    }

    let club_owns_prompts = crate::strip_club::owns_escort_prompts();

    // Poll native CUiPrompt slots [6..9] ONLY when `strip_club` does not own them this frame.
    let (p_primary, p_secondary, p_cancel) = if club_owns_prompts {
        (false, false, false)
    } else {
        crate::prompt::poll_escort_triggered()
    };

    let Ok(mut st) = STATE.lock() else { return };

    if OUTFIT_RESTORED.swap(false, Ordering::AcqRel) {
        st.solo_outfit = SoloOutfitStage::Clothed;
    }

    // The current phase must not time out while the game or a dialog holds this tick back.
    let since_last_tick_ms = now.saturating_sub(st.last_running_tick_ms);
    st.last_running_tick_ms = now;
    if since_last_tick_ms > 500 {
        st.client_entered_phase_ms = (st.client_entered_phase_ms + since_last_tick_ms).min(now);
    }

    // 1) Scan nearby stripper pole every 250ms when on foot & idle (allowed solo OR with a paying incall client!)
    if in_veh.is_none()
        && st.dance_mode == DanceMode::None
        && st.solicit == SolicitPhase::Idle
        && (!companion_active || paying_client_active)
    {
        if now.saturating_sub(st.last_pole_scan_ms) >= 250 {
            st.last_pole_scan_ms = now;
            let pole = scan_nearby_stripper_pole(ppos, &mut st.snapped_stage_poles);
            if let Some(pt) = pole {
                let sig = (pt.entity, pt.key64);
                if st.last_logged_pole_sig != sig {
                    st.last_logged_pole_sig = sig;
                    tracing::info!(
                        "intimacy[pole]: detected real stripper pole ent={:#x} key={:#018x} bldg={} center=({:.3},{:.3},{:.3}) raw=({:.3},{:.3},{:.3}) bb_min=({:.3},{:.3},{:.3}) bb_max=({:.3},{:.3},{:.3}) floor_z={:.3} dist={:.2}m",
                        pt.entity,
                        pt.key64,
                        pt.is_building,
                        pt.world_pos.x,
                        pt.world_pos.y,
                        pt.world_pos.z,
                        pt.raw_pos.x,
                        pt.raw_pos.y,
                        pt.raw_pos.z,
                        pt.bb_min.x,
                        pt.bb_min.y,
                        pt.bb_min.z,
                        pt.bb_max.x,
                        pt.bb_max.y,
                        pt.bb_max.z,
                        pt.floor_z,
                        pt.dist_2d
                    );
                }
            }
            st.nearby_pole = pole;
        }
    } else if st.dance_mode != DanceMode::None || in_veh.is_some() || (companion_active && !paying_client_active) {
        st.nearby_pole = None;
    }
    NEAR_POLE_FAST.store(st.nearby_pole.is_some(), Ordering::Release);

    // 2) Handle Street Twerk / Private Client Floor Dance Toggle (`T` on KB or `LB + D-Pad Down` on Controller)
    let on_a_date = companion_active && !paying_client_active;
    if twerk_toggle_pressed && in_veh.is_none() && on_a_date {
        show_on_a_date_notice();
    } else if twerk_toggle_pressed && in_veh.is_none() {
        match st.dance_mode {
            DanceMode::None if st.solicit == SolicitPhase::Idle => {
                st.dance_mode = DanceMode::StreetTwerk;
                st.move_idx = 0;
                queue_move_anim(&mut st, now);
                if paying_client_active {
                    undress::request_toast(
                        "PRIVATE DANCE SHOW",
                        "Dancing for your client! [Y/E] Next Dance, [X/G] Strip, [B] Finish & Collect Cash",
                        4.0,
                    );
                    tracing::info!("intimacy[dance]: started Private Floor/Twerk Show for paying client via toggle");
                } else {
                    let indoors = get_interior_at_coords(ppos) != 0;
                    if !SOLICIT_ENABLED.load(Ordering::Relaxed) || crate::strip_club::is_on_shift() {
                        show_just_dancing_notice();
                    } else if indoors {
                        begin_soliciting(&mut st, ClientSource::Pedestrians, now);
                    } else {
                        st.solicit = SolicitPhase::ChoosingClientSource;
                        crate::native_ui::open_client_source_modal();
                    }
                    tracing::info!(
                        "intimacy[dance]: started Street Twerk (indoors={indoors}, solicit={:?})",
                        st.solicit
                    );
                }
            }
            DanceMode::StreetTwerk | DanceMode::Pole { .. } => {
                let was_soliciting = st.solicit == SolicitPhase::Soliciting;
                let restore_outfit = !crate::strip_club::is_on_shift();
                stop_dance_inner(&mut st, restore_outfit);
                if was_soliciting {
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                }
                tracing::info!("intimacy[dance]: stopped dancing via toggle");
            }
            _ => {}
        }
    }

    if st.dance_mode == DanceMode::None && st.solicit == SolicitPhase::Idle
        && in_veh.is_none() && !companion_active && !club_owns_prompts && !p_primary
        && !crate::strip_club::is_on_shift() && !crate::flirt::is_in_progress()
        && crate::ambient::enabled() && !is_cellphone_active() && crate::game_is_foreground()
    {
        let EscortState { ambient, ambient_declined_peds, .. } = &mut *st;
        if let Some(candidate) = ambient.poll(
            now, crate::rva::ActiveProtagonist::Lucia, player, ppos, ambient_declined_peds,
        ) {
            // Selection is provisional. No actor protection, prompts or tasks
            // until the script thread confirms the current generation and owner.
            st.pending_walk_up = Some(candidate);
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
    }

    // 3) Handle Starting Pole Dance (`[Y / E] Dance on Pole` — solo OR for a paying incall client!)
    let mut just_started_pole = false;
    if st.dance_mode == DanceMode::None
        && st.solicit == SolicitPhase::Idle
        && in_veh.is_none()
        && (!companion_active || paying_client_active)
    {
        if let Some(pole) = st.nearby_pole {
            if p_primary {
                let mv0 = POLE_MOVES[0];
                let (stand_pos, stand_yaw, exit_pos, exit_yaw) =
                    compute_pole_transforms_live(pole.world_pos, pole.floor_z, ppos, mv0);
                st.dance_mode = DanceMode::Pole {
                    pole_pos: pole.world_pos,
                    floor_z: pole.floor_z,
                    stand_pos,
                    stand_yaw,
                    nudge_pos: Vec3::ZERO,
                    nudge_yaw: 0.0,
                    exit_pos,
                    exit_yaw,
                    locked_ped: player,
                    started_ms: now,
                };
                st.move_idx = 0;
                st.pending_pole_exit = None;
                st.pending_pole_renudge_at_ms = 0;
                st.pending_clear_player_tasks = true;
                st.pending_clear_force_idle = false;
                queue_move_anim(&mut st, now);
                just_started_pole = true;
                undress::request_toast(
                    "STRIPPER POLE",
                    "Dancing on the pole! [Y/E] Next Move, [X/G] Strip, [B] Stop | RB+Sticks: Move",
                    3.5,
                );
                tracing::info!(
                    "intimacy[pole]: started native Pole Dance at pole_center=({:.3},{:.3},{:.3}) floor_z={:.3} exit=({:.3},{:.3},{:.3}) yaw={:.2}",
                    pole.world_pos.x,
                    pole.world_pos.y,
                    pole.world_pos.z,
                    pole.floor_z,
                    exit_pos.x,
                    exit_pos.y,
                    exit_pos.z,
                    stand_yaw
                );
            }
        }
    }

    // 4) Handle In-Dance Controls (Cycle Move / Strip Outfit / Stop)
    if st.dance_mode != DanceMode::None && !just_started_pole {
        // Ensure script-thread native pole camera keeps ticking every frame while on a pole.
        if matches!(st.dance_mode, DanceMode::Pole { .. }) {
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }

        // One-shot read-only bone alignment telemetry ~360ms after a pole move starts (once the
        // 0.28s blend-in completes). We deliberately do NOT lower `stand_pos.z` in a loop here:
        // `TASK_SCRIPTED_ANIMATION` + native Foot-IK already ground flat-stage clips cleanly onto
        // `floor_z`, whereas repeatedly pushing `ent.z` down fights Foot-IK and sinks the ped into
        // the stage floor.
        if st.pole_ground_samples_left > 0
            && st.pole_ground_next_ms != 0
            && now >= st.pole_ground_next_ms
        {
            st.pole_ground_samples_left = 0;
            st.pole_ground_next_ms = 0;
            if let DanceMode::Pole { pole_pos, floor_z, .. } = st.dance_mode {
                let ent_d = ppos.sub(pole_pos);
                let pelv = entity_bone_world_pos(player, joaat32("SKEL_Pelvis")).map(|v| v.sub(pole_pos));
                let lhand_w = entity_bone_world_pos(player, joaat32("SKEL_L_Hand"));
                let rhand_w = entity_bone_world_pos(player, joaat32("SKEL_R_Hand"));
                let ltoe_w = entity_bone_world_pos(player, joaat32("SKEL_L_Toe0"));
                let rtoe_w = entity_bone_world_pos(player, joaat32("SKEL_R_Toe0"));
                let lfoot_w = entity_bone_world_pos(player, joaat32("SKEL_L_Foot"));
                let rfoot_w = entity_bone_world_pos(player, joaat32("SKEL_R_Foot"));
                let toe_min_z = match (ltoe_w, rtoe_w) {
                    (Some(a), Some(b)) => Some(a.z.min(b.z)),
                    (Some(a), None) | (None, Some(a)) => Some(a.z),
                    (None, None) => None,
                };
                let foot_min_z = match (lfoot_w, rfoot_w) {
                    (Some(a), Some(b)) => Some(a.z.min(b.z)),
                    (Some(a), None) | (None, Some(a)) => Some(a.z),
                    (None, None) => None,
                };
                let lhand = lhand_w.map(|v| v.sub(pole_pos));
                let rhand = rhand_w.map(|v| v.sub(pole_pos));
                let mv_label = POLE_MOVES.get(st.move_idx).map_or("?", |m| m.label);
                tracing::info!(
                    "intimacy[pole-align]: move='{}' ent_d=({:.3},{:.3},z={:.3} above_floor={:.3}) pelvis_d={:?} lhand_d={:?} rhand_d={:?} toe_above={:?} foot_above={:?}",
                    mv_label,
                    ent_d.x,
                    ent_d.y,
                    ent_d.z,
                    ppos.z - floor_z,
                    pelv.map(|v| (v.x, v.y, v.z)),
                    lhand.map(|v| (v.x, v.y, v.z)),
                    rhand.map(|v| (v.x, v.y, v.z)),
                    toe_min_z.map(|z| z - floor_z),
                    foot_min_z.map(|z| z - floor_z),
                );
            }
        }

        // Stop automatically if player got into a car.
        if in_veh.is_some() {
            stop_dance_inner(&mut st, false);
        } else {
            if !is_talking_to_client(&st, ppos) {
                if p_primary {
                    let bank_len = match st.dance_mode {
                        DanceMode::Pole { .. } => POLE_MOVES.len(),
                        DanceMode::StreetTwerk => TWERK_MOVES.len(),
                        DanceMode::None => 1,
                    };
                    if let Some(prev_anim) = st.active_anim.take() {
                        st.pending_stop_anim = Some(prev_anim);
                    }
                    let next_idx = (st.move_idx + 1) % bank_len.max(1);
                    st.move_idx = next_idx;
                    if let DanceMode::Pole {
                        pole_pos,
                        floor_z,
                        ref mut stand_pos,
                        stand_yaw,
                        nudge_pos,
                        nudge_yaw,
                        ..
                    } = st.dance_mode
                    {
                        let mv = POLE_MOVES[next_idx];
                        let ey = stand_yaw + nudge_yaw;
                        let eff_yaw = ey.sin().atan2(ey.cos());
                        *stand_pos = compute_pole_move_anchor(
                            pole_pos,
                            floor_z,
                            eff_yaw,
                            mv.grip_right,
                            mv.grip_fwd,
                            mv.base_z_offset,
                        )
                        .add(nudge_pos);
                    }
                    st.pending_pole_renudge_at_ms = 0;
                    st.pole_ground_next_ms = 0;
                    st.pole_ground_samples_left = 0;
                    queue_move_anim(&mut st, now);
                } else if p_secondary {
                    // Cycle Clothed -> TopOff -> FullNude -> Clothed using VISF's 42-slot undress!
                    st.solo_outfit = match st.solo_outfit {
                        SoloOutfitStage::Clothed => SoloOutfitStage::TopOff,
                        SoloOutfitStage::TopOff => SoloOutfitStage::FullNude,
                        SoloOutfitStage::FullNude => SoloOutfitStage::Clothed,
                    };
                    match st.solo_outfit {
                        SoloOutfitStage::Clothed => {
                            if crate::strip_club::is_on_shift() {
                                crate::strip_club::reapply_shift_outfit(player);
                                undress::request_toast("OUTFIT", "Stage outfit restored", 2.0);
                            } else {
                                undress::request_restore_all();
                                undress::request_toast("OUTFIT", "Outfit restored", 2.0);
                            }
                        }
                        SoloOutfitStage::TopOff => {
                            undress::request_strip(player, StripLevel::Top, true);
                            undress::request_toast("OUTFIT", "Top removed", 2.0);
                        }
                        SoloOutfitStage::FullNude => {
                            undress::request_strip(player, StripLevel::Full, true);
                            undress::request_toast("OUTFIT", "Full nude", 2.0);
                        }
                    }
                } else if p_cancel {
                    // Stopping twerk cancels Soliciting only if no client has locked on yet; if a
                    // client is already pulling over or waiting, let Lucia stand normally to
                    // meet him! (Use `Wave Client Off` to dismiss him.)
                    let was_scanning_only = st.solicit == SolicitPhase::Soliciting;
                    let restore_outfit =
                        (was_scanning_only || st.solicit == SolicitPhase::Idle) && !crate::strip_club::is_on_shift();
                    stop_dance_inner(&mut st, restore_outfit);
                    if was_scanning_only {
                        st.solicit = SolicitPhase::Idle;
                        set_desired_objective(&mut st, None);
                    }
                    tracing::info!("intimacy[dance]: stopped dancing via [B] prompt");
                }
            }
        }
    }

    // 5) Street Solicitation & Client Lifecycle State Machine
    match st.solicit {
        SolicitPhase::Idle => {}
        // Runs already in the tick that opens the menu, so it has to wait for the answer.
        SolicitPhase::ChoosingClientSource if crate::native_ui::is_modal_open() => {}
        SolicitPhase::ChoosingClientSource => match crate::native_ui::take_client_source() {
            Some(source) if st.dance_mode == DanceMode::StreetTwerk => begin_soliciting(&mut st, source, now),
            _ => {
                st.solicit = SolicitPhase::Idle;
                if st.dance_mode == DanceMode::StreetTwerk {
                    show_just_dancing_notice();
                }
            }
        },
        SolicitPhase::Soliciting => {
            if st.dance_mode != DanceMode::StreetTwerk {
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if now.saturating_sub(st.last_traffic_scan_ms) >= TRAFFIC_SCAN_INTERVAL_MS {
                let since_last_scan_ms = now.saturating_sub(st.last_traffic_scan_ms);
                let source = st.client_source;
                let noticed = st.traffic_scan(now, |counter| {
                    crate::flirt::roll_0_99(now, entity_handle(player).unwrap_or(0), counter)
                });
                let long_wait = noticed == Some(TrafficScan::PassingThenParked);
                let EscortState { declined_vehs, scanned_cars, .. } = &mut *st;
                // Runs even if nobody noticed her, because it also measures how fast the cars are going.
                let (passing, stats) = if source.includes_drivers() {
                    scan_passing_male_client(player, ppos, declined_vehs, scanned_cars, since_last_scan_ms, now)
                } else {
                    (None, TrafficScanStats::default())
                };
                let found = passing.filter(|_| noticed.is_some());
                // There is nearly always a man on foot around, so drivers get a head start.
                let pedestrian_notices = match source {
                    ClientSource::Drivers => false,
                    ClientSource::Pedestrians => noticed.is_some(),
                    ClientSource::Both => long_wait,
                } && crate::ambient::free_roam()
                    && !is_cellphone_active();
                if let Some(PassingClient { driver, car: veh, car_pos: vpos, passing_point }) = found {
                    let pullup = probe_world_ray(
                        Vec3::new(passing_point.x, passing_point.y, ppos.z + 3.0),
                        Vec3::new(passing_point.x, passing_point.y, ppos.z - 8.0),
                        WORLD_PROBE_FLAGS_MAP,
                    )
                    .unwrap_or(passing_point);
                    st.client_ped = driver;
                    st.client_veh = veh;
                    st.client_configured = false;
                    st.drive_refusals = 0;
                    st.pending_player_board_car = false;
                    st.pullup_pos = pullup;
                    st.solicit = SolicitPhase::ClientApproaching;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    reset_car_tracking(&mut st, vpos, now);
                    undress::set_protected_escort_entities(driver, veh);
                    st.desired_blip_pos = Some((vpos, "Client", false));
                    set_desired_objective(
                        &mut st,
                        Some("A ~COLOR_MISSION_SIDE~client~s~ noticed you. Wait for him to pull over."),
                    );
                    undress::request_toast(
                        "CLIENT APPROACHING",
                        "A guy spotted you and is pulling over!",
                        3.5,
                    );
                    tracing::info!(
                        "intimacy[escort]: locked onto male client ped={driver:#x} veh={veh:#x} dist={:.1}m pullup=({:.1},{:.1},{:.1}) side={:.1}m [scan: total={} range={} size={} seats={} drv={} solo={} passing={} male={}]",
                        ppos.dist_2d(vpos),
                        pullup.x,
                        pullup.y,
                        pullup.z,
                        pullup.dist_2d(ppos),
                        stats.total,
                        stats.in_range,
                        stats.size_ok,
                        stats.seats_ok,
                        stats.has_driver,
                        stats.solo,
                        stats.passing,
                        stats.male_ok,
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if let Some(candidate) =
                    pedestrian_notices.then(|| find_pedestrian_client(&mut st, player, ppos, now)).flatten()
                {
                    st.pending_walk_up = Some(candidate);
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if source.includes_drivers() && long_wait {
                    // No live solo male driver came by -> spawn a real persistent
                    // `POPTYPE_MISSION` male companion client into a nearby empty civilian car
                    // (exact `bootycall.rs` companion pipeline + `PED::SET_PED_INTO_VEHICLE`).
                    if let Some((veh, vpos)) =
                        scan_nearby_parked_client_car(ppos, &st.declined_vehs, now)
                    {
                        st.spawn_target_veh = veh;
                        st.spawn_look_checked = false;
                        st.spawn_look12 = None;
                        st.spawn_look_wait_ms = 0;
                        if st.spawn_model_req.is_none() {
                            st.spawn_model_req = Some(PinnedPedModelReq::new_boxed());
                        }
                        st.pending_release_model_req = false;
                        st.solicit = SolicitPhase::SpawningClient;
                        st.client_entered_phase_ms = now;
                        let arch = STREET_CLIENT_ROSTER
                            [st.spawn_roster_idx % STREET_CLIENT_ROSTER.len()];
                        tracing::info!(
                            "intimacy[escort]: no client among the passing drivers -> spawning persistent companion '{}' into nearby car veh={veh:#x} dist={:.1}m",
                            arch.name,
                            ppos.dist_2d(vpos)
                        );
                        HAS_SCRIPT_WORK.store(true, Ordering::Release);
                    } else if now.saturating_sub(st.last_scan_log_ms) >= 5_000 {
                        st.last_scan_log_ms = now;
                        tracing::info!(
                            "intimacy[escort]: soliciting scan (no nearby male driver or empty car within 48m) total={} in_range={} size_ok={} seats_ok={} has_driver={} solo={} passing={} male_ok={} sample_reject={:?}",
                            stats.total,
                            stats.in_range,
                            stats.size_ok,
                            stats.seats_ok,
                            stats.has_driver,
                            stats.solo,
                            stats.passing,
                            stats.male_ok,
                            stats.sample_reject,
                        );
                    }
                } else if now.saturating_sub(st.last_scan_log_ms) >= 5_000 {
                    st.last_scan_log_ms = now;
                    tracing::info!(
                        "intimacy[escort]: soliciting scan (no match yet, source={source:?}) total={} in_range={} size_ok={} seats_ok={} has_driver={} solo={} passing={} male_ok={} sample_reject={:?}",
                        stats.total,
                        stats.in_range,
                        stats.size_ok,
                        stats.seats_ok,
                        stats.has_driver,
                        stats.solo,
                        stats.passing,
                        stats.male_ok,
                        stats.sample_reject,
                    );
                }
            }
        }
        SolicitPhase::SpawningClient => {
            if st.dance_mode != DanceMode::StreetTwerk {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if st.spawn_target_veh == 0
                || !is_vehicle_live(st.spawn_target_veh)
                || now.saturating_sub(st.client_entered_phase_ms) >= 12_000
            {
                tracing::warn!("intimacy[escort]: SpawningClient target lost/timed out -> resuming Soliciting");
                st.spawn_target_veh = 0;
                if st.spawn_model_req.is_some() {
                    st.pending_release_model_req = true;
                }
                st.start_soliciting(now);
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            } else {
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
        SolicitPhase::ClientApproaching | SolicitPhase::PullingOver | SolicitPhase::ClientWaiting
            if has_other_passengers(st.client_veh, st.client_ped, player) =>
        {
            tracing::info!("intimacy[escort]: client is not alone in his car -> releasing");
            release_client_inner(&mut st, true, now);
            resume_soliciting(&mut st, now);
        }
        SolicitPhase::ClientApproaching => {
            if is_client_lost(&st) {
                tracing::info!("intimacy[escort]: approaching client lost -> resuming scan");
                release_client_inner(&mut st, false, now);
                resume_soliciting(&mut st, now);
            } else if let Some(vpos) = entity_world_pos(st.client_veh) {
                let d2 = ppos.dist_2d(vpos);
                let elapsed = now.saturating_sub(st.client_entered_phase_ms);
                st.desired_blip_pos = Some((vpos, "Client", false));

                let refused = st.drive_refusals >= MAX_DRIVE_REFUSALS;

                if refused || elapsed >= 24_000 || d2 > 115.0 {
                    tracing::info!(
                        "intimacy[escort]: approaching client timed out/left at dist={d2:.1}m (refused={refused}) -> releasing"
                    );
                    release_client_inner(&mut st, true, now);
                    resume_soliciting(&mut st, now);
                } else if d2.min(vpos.dist_2d(st.pullup_pos)) <= PULL_OVER_DISTANCE_M {
                    st.solicit = SolicitPhase::PullingOver;
                    st.client_entered_phase_ms = now;
                    aim_pull_over(&mut st, ppos, vpos);
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if now.saturating_sub(st.last_drive_cmd_ms) >= 2_500 {
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::ClientWalkingToPlayer => {
            if let Some(client_pos) = entity_world_pos(st.client_ped) {
                let distance_m = ppos.dist_2d(client_pos);
                st.desired_blip_pos = Some((client_pos, "Client", false));
                if distance_m <= CLIENT_TALK_DISTANCE_M {
                    tracing::info!("intimacy[escort]: walk-up client reached Lucia (dist={distance_m:.1}m)");
                    begin_client_wait(&mut st, now);
                } else if distance_m > WALK_UP_LOST_DISTANCE_M
                    || now.saturating_sub(st.client_entered_phase_ms) >= WALK_UP_LIMIT_MS
                {
                    tracing::info!("intimacy[escort]: walk-up client lost/timed out (dist={distance_m:.1}m) -> releasing");
                    release_client_inner(&mut st, true, now);
                    resume_soliciting(&mut st, now);
                }
            }
        }
        SolicitPhase::PullingOver => {
            if is_client_lost(&st) {
                tracing::info!("intimacy[escort]: client lost while pulling over -> resuming scan if still twerking");
                release_client_inner(&mut st, false, now);
                resume_soliciting(&mut st, now);
            } else if let Some(vpos) = entity_world_pos(st.client_veh) {
                st.desired_blip_pos = Some((vpos, "Client", false));
                let elapsed = now.saturating_sub(st.client_entered_phase_ms);
                let off_target_m = vpos.dist_2d(st.pullup_pos);
                st.pull_over_closest_m = st.pull_over_closest_m.min(off_target_m);
                track_car_stillness(&mut st, vpos, 0.45, now);
                let stopped = is_car_still_for(&st, 500, now);
                let arrived = stopped && off_target_m <= PULL_OVER_ARRIVAL_M;
                let overdue = elapsed >= PULL_OVER_LIMIT_MS;
                if arrived || (overdue && stopped) {
                    tracing::info!(
                        "intimacy[escort]: client waiting in his car (arrived={arrived}, off_target={off_target_m:.1}m, dist={:.1}m, seats={:?})",
                        ppos.dist_2d(vpos),
                        vehicle_num_seats(st.client_veh),
                    );
                    begin_client_wait(&mut st, now);
                } else if overdue {
                    tracing::info!("intimacy[escort]: client never stopped (off_target={off_target_m:.1}m) -> releasing");
                    release_client_inner(&mut st, true, now);
                    resume_soliciting(&mut st, now);
                } else if off_target_m > st.pull_over_closest_m + PULL_OVER_MISSED_M {
                    aim_pull_over(&mut st, ppos, vpos);
                }
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            }
        }
        SolicitPhase::ClientWaiting => {
            if is_client_lost(&st) {
                release_client_inner(&mut st, false, now);
                resume_soliciting(&mut st, now);
            } else if let Some(cpos) = entity_world_pos(st.client_ped) {
                let car_pos = entity_world_pos(st.client_veh);
                let d_near = ppos.dist_2d(cpos).min(car_pos.map_or(f32::MAX, |pos| ppos.dist_2d(pos)));
                let talking = is_talking_to_client(&st, ppos);
                let (p_negotiate, p_wave_off) =
                    if st.walk_up_handle.is_some() { (p_primary, p_secondary) } else { (p_secondary, p_cancel) };
                if let Some(car_pos) = car_pos {
                    track_car_stillness(&mut st, car_pos, 1.0, now);
                }
                st.desired_blip_pos = Some((cpos, "Client", false));
                let (max_distance_m, limit_ms) = if st.walk_up_handle.is_some() {
                    (WALK_UP_WAIT_DISTANCE_M, WALK_UP_WAIT_LIMIT_MS)
                } else {
                    (CLIENT_WAIT_DISTANCE_M, CLIENT_WAIT_LIMIT_MS)
                };
                if d_near > max_distance_m || now.saturating_sub(st.client_entered_phase_ms) >= limit_ms {
                    tracing::info!("intimacy[escort]: waiting client left/timed out (dist={d_near:.1}m)");
                    release_client_inner(&mut st, true, now);
                    resume_soliciting(&mut st, now);
                } else if (st.client_veh != 0 && in_veh == Some(st.client_veh)) || (talking && p_negotiate) {
                    st.solicit = SolicitPhase::Negotiating;
                    st.client_entered_phase_ms = now;
                    crate::native_ui::open_street_escort_modal(
                        RATE_KEEP_OUTFIT_USD,
                        RATE_NAKED_USD,
                        st.walk_up_handle.is_some(),
                    );
                } else if talking && p_wave_off {
                    tracing::info!("intimacy[escort]: player waved off waiting client");
                    release_client_inner(&mut st, true, now);
                    resume_soliciting(&mut st, now);
                }
            }
        }
        SolicitPhase::Negotiating => {
            if now.saturating_sub(st.client_entered_phase_ms) >= 60_000 {
                st.solicit = SolicitPhase::ClientWaiting;
                st.client_entered_phase_ms = now;
            }
        }
        SolicitPhase::FollowToCar => {
            if is_client_lost(&st) {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let (Some(cpos), Some(vpos)) =
                (entity_world_pos(st.client_ped), entity_world_pos(st.client_veh))
            {
                track_car_stillness(&mut st, vpos, 1.0, now);
                let client_in_car = is_client_in_car(st.client_ped, st.client_veh);
                let player_in_car = in_veh == Some(st.client_veh);
                let blip_pt = if client_in_car { vpos } else { cpos };
                st.desired_blip_pos = Some((blip_pt, "Client", false));

                // Native primary prompt `[Y / E] Get In Passenger Seat`. With the game's Taxi/RydeMe
                // flags (`veh lock flag 44` + `SET_VEHICLE_EXCLUSIVE_DRIVER` + player config
                // flag `539`), `[Y / E]` boards the front passenger seat via
                // real `TASK_ENTER_VEHICLE` (`0x0580_3700`, `seat = 0`, `flags = 0x41`) with zero carjacking.
                if !player_in_car && ppos.dist_2d(vpos) <= 5.5 && p_primary {
                    st.pending_player_board_car = true;
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }

                let (driver_opt, pass_opt) = find_vehicle_front_occupants(st.client_veh);
                let player_entering = st.player_enter_task_active;
                let client_entering = st.client_enter_task_active;
                let both_fully_seated = player_in_car
                    && client_in_car
                    && !player_entering
                    && !client_entering
                    && driver_opt == Some(st.client_ped);
                let player_driving_ready = player_in_car
                    && !player_entering
                    && driver_opt == Some(player)
                    && (client_in_car || now.saturating_sub(st.client_entered_phase_ms) >= 12_000);

                // Wait 1.0s after BOTH enter animations finish (`tid 0x30` cleared, doors closed)
                // so the car never accelerates out from under Lucia mid-boarding.
                if both_fully_seated || player_driving_ready {
                    if st.both_seated_since_ms == 0 {
                        st.both_seated_since_ms = now;
                    }
                } else {
                    st.both_seated_since_ms = 0;
                }

                let ready_to_go =
                    st.both_seated_since_ms != 0 && now.saturating_sub(st.both_seated_since_ms) >= 1_000;
                if ready_to_go
                    && st.client_was_spawned
                    && both_fully_seated
                    && is_deserted(vpos, st.client_ped)
                {
                    tracing::info!("intimacy[escort]: nobody around the spawned client's car -> staying here");
                    begin_parking(&mut st, now);
                } else if ready_to_go {
                    st.rejected_spot = None;
                    start_ride(&mut st, now);
                    st.solicit = SolicitPhase::DrivingToSpot;
                    st.client_entered_phase_ms = now;
                    st.player_out_of_car_since_ms = 0;
                    if driver_opt == Some(player) {
                        set_desired_objective(
                            &mut st,
                            Some("Drive to a ~COLOR_MISSION_SIDE~secluded spot~s~ and park."),
                        );
                    } else {
                        set_desired_objective(
                            &mut st,
                            Some("Ride with the ~COLOR_MISSION_SIDE~client~s~ to a secluded spot."),
                        );
                    }
                    tracing::info!(
                        "intimacy[escort]: both fully seated in veh={:#x} (drv={driver_opt:#x?} pass={pass_opt:#x?} p_ent={player_entering} c_ent={client_entering}) -> DrivingToSpot ({:.1},{:.1},{:.1}) dist={:.0}m",
                        st.client_veh,
                        st.ride.spot.x,
                        st.ride.spot.y,
                        st.ride.spot.z,
                        vpos.dist_2d(st.ride.spot)
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if now.saturating_sub(st.client_entered_phase_ms) >= 180_000
                    || (ppos.dist_2d(vpos) > 110.0 && ppos.dist_2d(cpos) > 110.0)
                {
                    tracing::info!("intimacy[escort]: FollowToCar timed out -> releasing client");
                    release_client_inner(&mut st, false, now);
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                } else {
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::DrivingToSpot => {
            let lost_entity = is_client_lost(&st);
            if in_veh != Some(st.client_veh) {
                if st.player_out_of_car_since_ms == 0 {
                    st.player_out_of_car_since_ms = now;
                }
            } else {
                st.player_out_of_car_since_ms = 0;
            }
            let exited_sustained = st.player_out_of_car_since_ms != 0
                && now.saturating_sub(st.player_out_of_car_since_ms) >= 600;
            if lost_entity || exited_sustained {
                let (d_opt, p_opt) = if is_vehicle_live(st.client_veh) {
                    find_vehicle_front_occupants(st.client_veh)
                } else {
                    (None, None)
                };
                tracing::info!(
                    "intimacy[escort]: exited client vehicle during ride -> cancelling job (lost={lost_entity} in_veh={in_veh:#x?} drv={d_opt:#x?} pass={p_opt:#x?} c_in_veh={:#x?})",
                    ped_current_vehicle(st.client_ped)
                );
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(vpos) = entity_world_pos(st.client_veh) {
                let (driver_opt, _) = find_vehicle_front_occupants(st.client_veh);
                let player_driving = driver_opt == Some(player);

                track_car_stillness(&mut st, vpos, 0.45, now);
                st.ride.update(vpos, now);

                if p_secondary {
                    st.park_early_requested = true;
                }

                let car_stopped = is_car_still_for(&st, 1_200, now);
                let arrived = !player_driving && st.ride.has_arrived(vpos, car_stopped);
                let player_parked = player_driving
                    && car_stopped
                    && now.saturating_sub(st.client_entered_phase_ms) >= 4_000;
                let stuck = !player_driving && st.ride.is_stuck();
                let overdue = !player_driving && st.ride.is_overdue();
                let ride_over = arrived || st.park_early_requested || player_parked || overdue;

                if stuck && !ride_over && st.rejected_spot.is_none() {
                    let blocked_spot = st.ride.spot;
                    st.rejected_spot = Some(blocked_spot);
                    start_ride(&mut st, now);
                    tracing::info!(
                        "intimacy[escort]: client stuck at ({:.1},{:.1},{:.1}) on the way to ({:.1},{:.1},{:.1}) -> trying ({:.1},{:.1},{:.1})",
                        vpos.x, vpos.y, vpos.z,
                        blocked_spot.x, blocked_spot.y, blocked_spot.z,
                        st.ride.spot.x, st.ride.spot.y, st.ride.spot.z,
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if ride_over || stuck {
                    begin_parking(&mut st, now);
                    if !player_driving && !stuck && is_parking_on_street(&st, vpos) {
                        st.pulling_over_to_park = true;
                        aim_pull_over(&mut st, ppos, vpos);
                    }
                    tracing::info!(
                        "intimacy[escort]: transitioning to Parking (arrived={arrived}, early={}, player_parked={player_parked}, stuck={stuck}, overdue={overdue}, d={:.1}m, closest={:.1}m, ride={}s)",
                        st.park_early_requested,
                        vpos.dist_2d(st.ride.spot),
                        st.ride.closest_m,
                        st.ride.elapsed_ms / 1000,
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                } else if !player_driving
                    && !is_ped_task_active(st.client_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                    && now.saturating_sub(st.last_drive_cmd_ms) >= 2_500
                {
                    // Only re-issue Taxi drive task if `tid 0xCD` actually dropped (never clobber active driving!).
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        // Lucia may already step out here: once he has parked, he gets out and follows her.
        SolicitPhase::Parking => {
            if is_client_lost(&st) {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(vpos) = entity_world_pos(st.client_veh).filter(|_| st.pulling_over_to_park) {
                let off_target_m = vpos.dist_2d(st.pullup_pos);
                st.pull_over_closest_m = st.pull_over_closest_m.min(off_target_m);
                track_car_stillness(&mut st, vpos, 0.45, now);
                let arrived = is_car_still_for(&st, 500, now) && off_target_m <= PULL_OVER_ARRIVAL_M;
                if arrived || now.saturating_sub(st.client_entered_phase_ms) >= PULL_OVER_LIMIT_MS {
                    tracing::info!("intimacy[escort]: pulled over to park (arrived={arrived}, off_target={off_target_m:.1}m)");
                    begin_parking(&mut st, now);
                } else if off_target_m > st.pull_over_closest_m + PULL_OVER_MISSED_M {
                    aim_pull_over(&mut st, ppos, vpos);
                }
                HAS_SCRIPT_WORK.store(true, Ordering::Release);
            } else if let Some(vpos) = entity_world_pos(st.client_veh) {
                track_car_stillness(&mut st, vpos, 0.45, now);
                let settled = is_car_still_for(&st, 600, now);
                let force_settle = now.saturating_sub(st.client_entered_phase_ms) >= PARK_SETTLE_LIMIT_MS;
                if settled || force_settle {
                    st.solicit = SolicitPhase::AtSecludedSpot;
                    st.client_entered_phase_ms = now;
                    st.last_drive_cmd_ms = 0;
                    st.client_exited_car_cmd_sent = false;
                    st.spot_walked_out = false;
                    st.last_group_check_ms = 0;
                    st.taxi_ride_flags_applied = false;
                    st.pending_clear_player_ride_flags = true;
                    st.desired_blip_pos = None;
                    st.blip_wants_route = false;
                    if let Some(cpos) = entity_world_pos(st.client_ped) {
                        if let Some((front, sec)) = furniture::solve_parked_car_targets_now(
                            st.client_veh,
                            player,
                            st.client_ped,
                            ppos,
                            cpos,
                        ) {
                            st.spot_primary_target = Some(front);
                            st.spot_secondary_target = sec;
                        }
                    }
                    set_desired_objective(
                        &mut st,
                        Some("Start inside the car, or step out and lead the ~COLOR_MISSION_SIDE~client~s~ to a spot (hood, wall, or street)."),
                    );
                    undress::request_toast(
                        "SECLUDED SPOT",
                        "Start in the car, or step out so he follows you to the hood, a wall, or the street!",
                        4.5,
                    );
                    tracing::info!(
                        "intimacy[escort]: car parked cleanly (settled={settled}, force={force_settle}) -> AtSecludedSpot (secondary={:?})",
                        st.spot_secondary_target.map(|t| t.kind),
                    );
                    HAS_SCRIPT_WORK.store(true, Ordering::Release);
                }
            }
        }
        SolicitPhase::AtSecludedSpot => {
            if !is_ped_live(st.client_ped) || is_ped_dead_or_dying(st.client_ped) {
                release_client_inner(&mut st, false, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            } else if let Some(cpos) = entity_world_pos(st.client_ped) {
                let d_client = ppos.dist_2d(cpos);
                let client_in_car = is_client_in_car(st.client_ped, st.client_veh);
                // Keep client blip visible while walking around on foot so she never loses him.
                st.desired_blip_pos = Some((cpos, "Client", false));

                if d_client > 65.0 {
                    tracing::info!("intimacy[escort]: Lucia walked >65m away at secluded spot -> releasing client");
                    release_client_inner(&mut st, true, now);
                    st.solicit = SolicitPhase::Idle;
                    set_desired_objective(&mut st, None);
                } else if in_veh == Some(st.client_veh) && is_vehicle_live(st.client_veh) {
                    // Inside the parked car: if Lucia stepped back in, wait until client is also inside
                    // before showing/launching inside-car scenes.
                    st.spot_walked_out = false;
                    st.desired_blip_pos = None;
                    if client_in_car {
                        if now.saturating_sub(st.last_car_check_ms) >= 400
                            || st.spot_primary_target.is_none()
                        {
                            st.last_car_check_ms = now;
                            if let Some((front, sec)) = furniture::solve_parked_car_targets_now(
                                st.client_veh,
                                player,
                                st.client_ped,
                                ppos,
                                cpos,
                            ) {
                                st.spot_primary_target = Some(front);
                                st.spot_secondary_target = sec;
                            }
                        }
                        if p_secondary {
                            if let Some(front) = st.spot_primary_target {
                                st.pending_launch_scene = Some(Some(front));
                            }
                        } else if p_cancel {
                            if let Some(sec) = st.spot_secondary_target {
                                st.pending_launch_scene = Some(Some(sec));
                            }
                        }
                    } else {
                        st.spot_primary_target = None;
                        st.spot_secondary_target = None;
                    }
                } else if in_veh.is_none() {
                    // Lucia walked out of the car -> client exits and follows her via native CPedGroup!
                    if !st.spot_walked_out {
                        lead_client_on_foot(&mut st);
                        tracing::info!(
                            "intimacy[escort]: Lucia stepped out at secluded spot -> client exiting & following on foot"
                        );
                    }
                    // Once client is on foot, scan real VISF context targets (Car Hood/Trunk/Truck Bed/Side, Wall, or indoor furniture).
                    if !client_in_car {
                        let in_interior = get_interior_at_coords(ppos) != 0;
                        let ctx = furniture::scan_context_targets(
                            player,
                            st.client_ped,
                            ppos,
                            entity_yaw(player),
                            cpos,
                            in_interior,
                            None,
                            None,
                            now,
                        );
                        st.spot_primary_target = ctx.map(|(p, _)| p);
                        st.spot_secondary_target = ctx.and_then(|(_, s)| s);

                        if (p_primary || p_secondary) && d_client <= 6.5 {
                            // Launch matched Hood/Trunk/TruckBed/Side/Wall/Furniture target, or open public street scene (`None`).
                            st.walk_up_launch_ready = false;
                            st.pending_launch_scene = Some(st.spot_primary_target);
                        } else if p_cancel {
                            tracing::info!("intimacy[escort]: Lucia cancelled at secluded spot -> dismissing client without payout");
                            let walk_up = st.walk_up_handle.is_some();
                            release_client_inner(&mut st, true, now);
                            st.solicit = SolicitPhase::Idle;
                            set_desired_objective(&mut st, None);
                            undress::request_toast(
                                "STREET CLIENT",
                                if walk_up {
                                    "You called it off. The client is leaving."
                                } else {
                                    "You called it off. Client is heading back to his car."
                                },
                                3.0,
                            );
                        }
                    } else {
                        st.spot_primary_target = None;
                        st.spot_secondary_target = None;
                    }
                }
            }
        }
        SolicitPhase::InScene => {}
        SolicitPhase::PayoutAndDismiss => {
            // Wait ~1.8s after scene exit for outfit restoration to settle, then send client on his way.
            if st.pending_payout_usd == 0 && now.saturating_sub(st.client_entered_phase_ms) >= 1_800 {
                release_client_inner(&mut st, true, now);
                st.solicit = SolicitPhase::Idle;
                set_desired_objective(&mut st, None);
            }
        }
    }

    // 6) Compute Desired Native Bottom-Right `CUiPrompt`s (`slot[6..9]`)
    // Only write prompt slots when `strip_club` is NOT currently owning them for indoor club actions.
    if !club_owns_prompts {
        let handed_back = st.was_club_owned;
        st.was_club_owned = false;
        let (want_p, want_s, want_c) =
            compute_desired_prompts(&st, ppos, in_veh, companion_active, paying_client_active);
        set_desired_prompts(&mut st, want_p, want_s, want_c);
        if handed_back {
            st.prompts_dirty = true;
        }
    } else {
        st.was_club_owned = true;
        // Clear cached labels so returning from club prompts always re-syncs cleanly.
        st.prompt_primary = None;
        st.prompt_secondary = None;
        st.prompt_cancel = None;
        st.prompts_dirty = false;
    }

    // Keep script & tid0 pumps alive whenever objective/blip/anim/client work is active.
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    if st.anim_req.is_some_and(|r| !r.dispatched && !r.dict_loaded)
        || st.pending_payout_usd > 0
        || st.pending_cash_verify.is_some()
        || st.pending_dismiss_client.is_some()
        || st.pending_clear_player_ride_flags
        || st.pending_release_model_req
        || st.prompts_dirty
        || matches!(st.dance_mode, DanceMode::Pole { .. })
        || st.pole_cam_id >= 0
        || st.pole_cam_rendering
        || st.solicit != SolicitPhase::Idle
    {
        HAS_SCRIPT_WORK.store(true, Ordering::Release);
    }
}

fn show_just_dancing_notice() {
    undress::request_toast("TWERK", "Twerking! [Y/E] Next Style, [B] Stop", 3.0);
}

fn show_on_a_date_notice() {
    undress::request_toast("ON A DATE", "You can't look for clients while you're on a date.", 3.0);
}

fn compute_desired_prompts(
    st: &EscortState,
    ppos: Vec3,
    in_veh: Option<usize>,
    companion_active: bool,
    paying_client_active: bool,
) -> (Option<&'static str>, Option<&'static str>, Option<&'static str>) {
    if companion_active {
        if !paying_client_active {
            return (None, None, None);
        }
        return match st.dance_mode {
            DanceMode::Pole { .. } => (
                Some("Next Pole Move"),
                Some(match st.solo_outfit {
                    SoloOutfitStage::Clothed => "Strip Top",
                    SoloOutfitStage::TopOff => "Strip Naked",
                    SoloOutfitStage::FullNude => "Put Outfit Back On",
                }),
                Some("Stop Dancing"),
            ),
            DanceMode::StreetTwerk => (
                Some("Next Dance Style"),
                Some(match st.solo_outfit {
                    SoloOutfitStage::Clothed => "Strip Top",
                    SoloOutfitStage::TopOff => "Strip Naked",
                    SoloOutfitStage::FullNude => "Put Outfit Back On",
                }),
                Some("Finish Show"),
            ),
            DanceMode::None if in_veh.is_none() && st.nearby_pole.is_some() => {
                (Some("Dance on Pole for Client"), None, None)
            }
            _ => (None, None, None),
        };
    }
    match st.solicit {
        SolicitPhase::ClientWaiting => {
            if in_veh.is_none() && is_talking_to_client(st, ppos) {
                return if st.walk_up_handle.is_some() {
                    (Some("Negotiate with Client"), Some("Wave Client Off"), None)
                } else {
                    (None, Some("Negotiate with Client"), Some("Wave Client Off"))
                };
            }
        }
        SolicitPhase::FollowToCar => {
            if in_veh.is_none()
                && st.client_veh != 0
                && entity_world_pos(st.client_veh).is_some_and(|vp| ppos.dist_2d(vp) <= 5.5)
            {
                return (Some("Get In Passenger Seat"), None, None);
            }
            return (None, None, None);
        }
        SolicitPhase::DrivingToSpot => {
            if in_veh == Some(st.client_veh) && !st.park_early_requested {
                return (None, Some("Tell Client to Park Here"), None);
            }
            return (None, None, None);
        }
        SolicitPhase::AtSecludedSpot => {
            if in_veh == Some(st.client_veh)
                && st.client_ped != 0
                && is_client_in_car(st.client_ped, st.client_veh)
            {
                // Inside parked car: keep `[Y / F]` completely free so Lucia can step out normally!
                let sec_label = match st.spot_secondary_target.map(|t| t.kind) {
                    Some(FurnitureKind::TruckBed) => Some("Truck Bed with Client"),
                    Some(FurnitureKind::CarRear) => Some("Backseat with Client"),
                    _ => None,
                };
                return (None, Some("Front Seat with Client"), sec_label);
            }
            if in_veh.is_none()
                && st.client_ped != 0
                && !is_client_in_car(st.client_ped, st.client_veh)
                && entity_world_pos(st.client_ped).is_some_and(|cp| ppos.dist_2d(cp) <= 6.5)
            {
                let prim_label = match st.spot_primary_target.map(|t| t.kind) {
                    Some(FurnitureKind::CarHood) => "Use Car Hood with Client",
                    Some(FurnitureKind::CarTrunk) => "Use Car Trunk with Client",
                    Some(FurnitureKind::TruckBed) => "Use Truck Bed with Client",
                    Some(FurnitureKind::CarSide) => "Use Car Side with Client",
                    Some(FurnitureKind::Wall) => "Use Wall with Client",
                    Some(FurnitureKind::Bed) => "Use Bed with Client",
                    Some(FurnitureKind::Couch) => "Use Couch with Client",
                    Some(FurnitureKind::Chair) => "Use Chair with Client",
                    Some(FurnitureKind::Table) => "Use Table with Client",
                    Some(FurnitureKind::Counter) => "Use Counter with Client",
                    _ => "Start with Client",
                };
                // Next to a car the game keeps `[Y]` for itself, unless the player holds the focus button.
                let at_car = st.spot_primary_target.is_some_and(|target| target.kind.is_car());
                let (primary, secondary) =
                    if at_car && !crate::focus::held() { (None, Some(prim_label)) } else { (Some(prim_label), None) };
                return (primary, secondary, Some("Cancel & Send Client Away"));
            }
            return (None, None, None);
        }
        SolicitPhase::ChoosingClientSource
        | SolicitPhase::Negotiating
        | SolicitPhase::Parking | SolicitPhase::InScene | SolicitPhase::PayoutAndDismiss => {
            return (None, None, None);
        }
        SolicitPhase::Idle
        | SolicitPhase::Soliciting
        | SolicitPhase::SpawningClient
        | SolicitPhase::ClientApproaching
        | SolicitPhase::PullingOver
        | SolicitPhase::ClientWalkingToPlayer => {}
    }

    match st.dance_mode {
        DanceMode::Pole { .. } => (
            Some("Next Pole Move"),
            Some(match st.solo_outfit {
                SoloOutfitStage::Clothed => "Strip Top",
                SoloOutfitStage::TopOff => "Strip Naked",
                SoloOutfitStage::FullNude => "Put Outfit Back On",
            }),
            Some("Stop Dancing"),
        ),
        DanceMode::StreetTwerk => (
            Some("Next Twerk Style"),
            Some(match st.solo_outfit {
                SoloOutfitStage::Clothed => "Strip Top",
                SoloOutfitStage::TopOff => "Strip Naked",
                SoloOutfitStage::FullNude => "Put Outfit Back On",
            }),
            Some("Stop Twerking"),
        ),
        DanceMode::None => {
            if in_veh.is_none() && st.nearby_pole.is_some() {
                (Some("Dance on Pole"), None, None)
            } else {
                (None, None, None)
            }
        }
    }
}

// ============================================================================
// Script-Thread Pump (Runs Inside `undress::hook_unlock` Under `RVA_NATIVES_LOCK`)
// ============================================================================

/// Executes all the Xbox title script-thread operations (anim dict streaming, `TASK_SCRIPTED_ANIMATION`,
/// `TASK_VEHICLE_*`, `CInventory::AddItemAutoResolve`, `CBlipManager`, `uiObjectivesDataProvider`,
/// and `CUiPrompt` updates). Caller MUST hold `RVA_NATIVES_LOCK`.
pub unsafe fn pump_script_thread_locked(now_ms: u64) {
    let Ok(mut st) = STATE.lock() else {
        return;
    };

    unsafe { validate_walk_up_locked(&mut st, now_ms) };

    // 1) Sync native `CUiPrompt` slots [6..9] (only if `strip_club` does not currently own them)
    if st.prompts_dirty && !crate::strip_club::owns_escort_prompts() {
        if crate::prompt::set_escort_prompts(st.prompt_primary, st.prompt_secondary, st.prompt_cancel) {
            st.prompts_dirty = false;
        } else {
            HAS_SCRIPT_WORK.store(true, Ordering::Release);
        }
    }

    // 2) Sync native bottom-center mission objective bar (`uiObjectivesDataProvider`)
    match st.desired_objective.as_deref() {
        Some(text) => {
            let changed = text != st.last_objective_sent;
            let refresh = now_ms.saturating_sub(st.last_objective_ms) >= 45_000;
            if changed || refresh {
                if set_native_objective_text(text, 90_000) {
                    st.last_objective_sent = text.to_owned();
                    st.last_objective_ms = now_ms;
                }
            }
        }
        None => {
            if !st.last_objective_sent.is_empty() {
                clear_native_objective_text();
                st.last_objective_sent.clear();
                st.last_objective_ms = 0;
            }
        }
    }

    // 3) Sync native companion map blip & GPS route (100% identical to live-verified `bootycall.rs`!)
    match st.desired_blip_pos {
        Some((pos, label, want_route)) => {
            if st.blip_handle == 0 {
                let sprite = joaat32("blip_ambient_partner");
                let id = unsafe {
                    create_native_blip_at_coords_locked(pos, BLIP_STYLE_OBJECTIVE, sprite, label)
                };
                if id != 0 {
                    st.blip_handle = id;
                    st.last_blip_update_ms = now_ms;
                    if want_route {
                        unsafe {
                            add_native_blip_modifier_locked(id, BLIP_MODIFIER_GPS_WAYPOINT);
                            set_native_gps_blip_locked(id);
                            set_native_blip_route_locked(id);
                        }
                        st.blip_wants_route = true;
                    }
                    tracing::info!(
                        "intimacy[escort]: created native companion blip_id={id} label='{label}' route={want_route} pos=({:.1},{:.1},{:.1})",
                        pos.x,
                        pos.y,
                        pos.z
                    );
                }
            } else if now_ms.saturating_sub(st.last_blip_update_ms) >= 250 {
                st.last_blip_update_ms = now_ms;
                unsafe { set_native_blip_coords_locked(st.blip_handle, pos) };
                if want_route && !st.blip_wants_route {
                    unsafe {
                        add_native_blip_modifier_locked(st.blip_handle, BLIP_MODIFIER_GPS_WAYPOINT);
                        set_native_gps_blip_locked(st.blip_handle);
                        set_native_blip_route_locked(st.blip_handle);
                    }
                    st.blip_wants_route = true;
                }
            }
        }
        None => {
            if st.blip_handle != 0 {
                let id = st.blip_handle;
                st.blip_handle = 0;
                st.blip_wants_route = false;
                unsafe {
                    clear_native_blip_route_locked();
                    set_native_gps_blip_locked(0);
                    remove_native_blip_locked(id);
                }
            }
        }
    }

    // 3b) Release any retired model streaming request cleanly on script thread
    if st.pending_release_model_req {
        st.pending_release_model_req = false;
        if let Some(ref mut req) = st.spawn_model_req {
            unsafe { req.release_locked() };
        }
        st.spawn_model_req = None;
    }

    // 3c) Persistent `POPTYPE_MISSION` companion client spawner (`bootycall.rs` pipeline + `SET_PED_INTO_VEHICLE`)
    if st.solicit == SolicitPhase::SpawningClient && st.spawn_target_veh != 0 {
        let target_veh = st.spawn_target_veh;
        if !is_vehicle_live(target_veh) {
            st.spawn_target_veh = 0;
            st.start_soliciting(now_ms);
        } else {
            let arch = STREET_CLIENT_ROSTER[st.spawn_roster_idx % STREET_CLIENT_ROSTER.len()];
            let model_idx_opt = st
                .spawn_model_req
                .as_mut()
                .and_then(|req| unsafe { req.poll_ready_locked(arch.model_key) });
            if let Some(model_idx) = model_idx_opt {
                let mut look_ready = false;
                if !st.spawn_look_checked {
                    st.spawn_look_checked = true;
                    let look = find_model_look_by_outfit(model_idx, arch.outfit_id)
                        .or_else(|| default_model_look(model_idx, 0));
                    st.spawn_look12 = look;
                    if let Some(l) = look {
                        if has_look_loaded(model_idx, &l) {
                            look_ready = true;
                        } else {
                            undress::request_preload_look(model_idx, l);
                            st.spawn_look_wait_ms = 0;
                        }
                    } else {
                        look_ready = true;
                    }
                } else if let Some(l) = st.spawn_look12 {
                    if st.spawn_look_wait_ms == 0 {
                        if let Some((resolved, loaded_now)) = undress::take_preloaded_look(model_idx) {
                            st.spawn_look12 = Some(resolved);
                            if loaded_now {
                                look_ready = true;
                            } else {
                                st.spawn_look_wait_ms = now_ms.max(1);
                            }
                        }
                    } else if has_look_loaded(model_idx, &l)
                        || now_ms.saturating_sub(st.spawn_look_wait_ms) >= 1_500
                    {
                        look_ready = true;
                    }
                } else {
                    look_ready = true;
                }

                if look_ready {
                    if let Some(vpos) = entity_world_pos(target_veh) {
                        let vyaw = entity_yaw(target_veh);
                        let spawn_pt = Vec3::new(vpos.x, vpos.y, vpos.z + 0.5);
                        if let Some(ped) = unsafe {
                            spawn_world_ped_stock_locked(model_idx, spawn_pt, vyaw, st.spawn_look12)
                        } {
                            let unlocked = unsafe { unlock_vehicle_doors_locked(target_veh) };
                            let seated = unsafe { set_ped_into_vehicle_locked(ped, target_veh, -1) };
                            let (rb, ra, blk) = unsafe { configure_escort_client_ped_locked(ped, true) };
                            st.client_original_relationship = Some(rb);
                            unsafe {
                                let _ = set_ped_config_flag_locked(ped, 180, false);
                            }
                            undress::set_protected_escort_entities(ped, target_veh);
                            undress::register_ped_male_nude_profile(ped, arch.nude_profile);
                            undress::request_preload_male_files(ped);

                            let ppos = local_player_ped()
                                .and_then(entity_world_pos)
                                .unwrap_or(vpos);
                            st.client_ped = ped;
                            st.client_veh = target_veh;
                            st.client_was_spawned = true;
                            st.client_configured = true;
                            st.pending_player_board_car = false;
                            st.spawn_target_veh = 0;
                            st.spawn_roster_idx = st.spawn_roster_idx.wrapping_add(1);
                            st.desired_blip_pos = Some((vpos, "Client", false));
                            reset_car_tracking(&mut st, vpos, now_ms);
                            begin_client_wait(&mut st, now_ms);
                            tracing::info!(
                                "intimacy[escort]: spawned persistent companion '{}' ped={ped:#x} into veh={target_veh:#x} dist={:.1}m unlocked={unlocked} seated={seated} rel={rb:#x}->{ra:#x} blk={blk}",
                                arch.name,
                                ppos.dist_2d(vpos)
                            );
                        } else {
                            tracing::warn!(
                                "intimacy[escort]: spawn_world_ped_stock_locked failed for '{}' (model_idx={model_idx}) -> resuming Soliciting",
                                arch.name
                            );
                            st.spawn_target_veh = 0;
                            st.spawn_roster_idx = st.spawn_roster_idx.wrapping_add(1);
                            st.start_soliciting(now_ms);
                        }
                    }
                }
            }
        }
    }

    // 4) Player `aiTaskTree` / transform operations (`STOP_ANIM_TASK`, `CLEAR_PED_TASKS`,
    //    `CLEAR_PED_TASKS_IMMEDIATELY`, `TASK_SCRIPTED_ANIMATION`, pole dismount `SET_ENTITY_COORDS`)
    //    are executed exclusively at the main-thread `scrThread::UpdateAll` (`tid == 0`) barrier in
    //    `pump_tid0_locked` where zero parallel ped-task worker threads are running and `STATE` is
    //    never held across engine calls. Arm `HAS_TID0_WORK` here if any are pending.
    if st.pending_stop_anim.is_some()
        || st.pending_clear_player_tasks
        || st.pending_pole_exit.is_some()
    {
        HAS_TID0_WORK.store(true, Ordering::Release);
    }

    // 4b) Debounced live nudge re-anchor for native pole dancing (`RB + Sticks` / `RB + L3`).
    if st.pending_pole_renudge_at_ms != 0 && now_ms >= st.pending_pole_renudge_at_ms {
        st.pending_pole_renudge_at_ms = 0;
        if matches!(st.dance_mode, DanceMode::Pole { .. })
            && !st.anim_req.is_some_and(|r| !r.dispatched)
        {
            queue_move_anim(&mut st, now_ms);
        }
    }

    // 4c) Native `camScriptDirector` Third-Person Pole Orbit Camera (`DEFAULT_SCRIPTED_CAMERA`).
    // Runs natively on the script thread so `camFollowPedCamera` + `camCollision` never slam into
    // low nightclub stage canopies or brass poles AND never trigger near-camera ped alpha fade/flashing.
    let want_pole_cam = if let DanceMode::Pole { pole_pos, floor_z, .. } = st.dance_mode {
        if is_first_person_view_active() {
            None
        } else {
            local_player_ped()
                .filter(|&p| ped_current_vehicle(p).is_none())
                .map(|player| (player, pole_pos, floor_z))
        }
    } else {
        None
    };
    if let Some((player, pole_pos, floor_z)) = want_pole_cam {
        let ppos = entity_world_pos(player).unwrap_or(pole_pos);
        let body = entity_bone_world_pos(player, joaat32("SKEL_Spine2"))
            .or_else(|| entity_bone_world_pos(player, joaat32("SKEL_Pelvis")))
            .unwrap_or(Vec3::new(ppos.x, ppos.y, floor_z + 1.0));
        let target_focus = Vec3::new(
            pole_pos.x + (body.x - pole_pos.x) * 0.40,
            pole_pos.y + (body.y - pole_pos.y) * 0.40,
            body.z.clamp(floor_z + 0.50, floor_z + 2.35),
        );
        let is_club = crate::strip_club::is_on_shift()
            || crate::strip_club::JACK_OF_HEARTS_STAGE_POLES
                .iter()
                .any(|sp| pole_pos.dist_2d(*sp) < 25.0);
        if !st.pole_cam_initialized {
            let default_dist = if is_club { 1.80 } else { 1.65 };
            let mut init_yaw = 0.0f32;
            let mut init_pitch = 0.08f32;
            let mut init_dist = default_dist;
            let mut init_fov = 45.0f32;
            if let Some((gpos, gfwd, gfov)) = gameplay_cam_frame() {
                let dx = gpos.x - target_focus.x;
                let dy = gpos.y - target_focus.y;
                let dz = gpos.z - target_focus.z;
                let hdist = dx.hypot(dy);
                if hdist > 0.25 && hdist < 10.0 {
                    init_yaw = dx.atan2(dy);
                    init_pitch = (dz / hdist.max(0.25)).atan().clamp(-0.35, 0.55);
                    init_dist = gpos.dist(target_focus).clamp(1.55, 1.95);
                } else if gfwd.x.hypot(gfwd.y) > 0.05 {
                    init_yaw = (-gfwd.x).atan2(-gfwd.y);
                }
                if gfov.is_finite() && gfov >= 35.0 && gfov <= 65.0 {
                    init_fov = gfov.clamp(44.0, 48.0);
                }
            }
            st.pole_cam_yaw = init_yaw;
            st.pole_cam_pitch = init_pitch;
            st.pole_cam_dist = init_dist;
            st.pole_cam_fov = init_fov;
            st.pole_cam_smooth_focus = target_focus;
            st.pole_cam_smooth_dist = init_dist;
            st.pole_cam_wall_dist = init_dist;
            st.pole_cam_ceiling_z = floor_z + 4.80;
            st.pole_cam_last_probe_ms = 0;
            st.pole_cam_delta_yaw = 0.0;
            st.pole_cam_delta_pitch = 0.0;
            st.pole_cam_delta_dist = 0.0;
            st.pole_cam_initialized = true;
        }

        st.pole_cam_yaw += st.pole_cam_delta_yaw;
        st.pole_cam_pitch = (st.pole_cam_pitch + st.pole_cam_delta_pitch).clamp(-0.42, 0.68);
        st.pole_cam_dist = (st.pole_cam_dist + st.pole_cam_delta_dist).clamp(1.20, 2.35);
        st.pole_cam_delta_yaw = 0.0;
        st.pole_cam_delta_pitch = 0.0;
        st.pole_cam_delta_dist = 0.0;

        // Smoothly track Lucia's spine/torso focus as she climbs up and slides down the pole.
        if st.pole_cam_smooth_focus.dist(target_focus) > 3.5 {
            st.pole_cam_smooth_focus = target_focus;
        } else {
            let f = st.pole_cam_smooth_focus;
            st.pole_cam_smooth_focus = Vec3::new(
                f.x + (target_focus.x - f.x) * 0.22,
                f.y + (target_focus.y - f.y) * 0.22,
                f.z + (target_focus.z - f.z) * 0.16,
            );
        }

        if st.pole_cam_last_probe_ms == 0 || now_ms.saturating_sub(st.pole_cam_last_probe_ms) >= 100
        {
            st.pole_cam_last_probe_ms = now_ms;
            let back_xy = Vec3::new(st.pole_cam_yaw.sin(), st.pole_cam_yaw.cos(), 0.0);
            let (ceil_z, wall_d) = probe_pole_cam_clearance(
                pole_pos,
                floor_z,
                st.pole_cam_smooth_focus,
                back_xy,
                st.pole_cam_dist,
            );
            st.pole_cam_ceiling_z = ceil_z;
            st.pole_cam_wall_dist = wall_d;
        }
        let target_dist = st.pole_cam_wall_dist.min(st.pole_cam_dist).clamp(1.15, 2.35);
        st.pole_cam_smooth_dist += (target_dist - st.pole_cam_smooth_dist) * 0.18;

        let cam_pos = compute_pole_script_cam_pose(
            st.pole_cam_smooth_focus,
            floor_z,
            st.pole_cam_ceiling_z,
            st.pole_cam_yaw,
            st.pole_cam_pitch,
            st.pole_cam_smooth_dist,
        );

        let mut newly_created = false;
        if st.pole_cam_id < 0 || !unsafe { script_cam_exists_locked(st.pole_cam_id) } {
            let id = unsafe { script_cam_create_locked() };
            if id >= 0 {
                st.pole_cam_id = id;
                newly_created = true;
            }
        }
        if st.pole_cam_id >= 0 {
            unsafe {
                script_cam_configure_locked(
                    st.pole_cam_id,
                    cam_pos,
                    st.pole_cam_smooth_focus,
                    st.pole_cam_fov,
                    0.08,
                );
            }
            if !st.pole_cam_rendering || newly_created {
                unsafe {
                    script_cam_set_active_locked(st.pole_cam_id, true);
                    script_cam_render_locked(true, true, 250);
                }
                st.pole_cam_rendering = true;
                POLE_CAM_ACTIVE.store(true, Ordering::Release);
                tracing::info!(
                    "intimacy[pole-cam]: activated native DEFAULT_SCRIPTED_CAMERA id={} dist={:.2}m fov={:.1} ceil_z={:.2} club={}",
                    st.pole_cam_id,
                    st.pole_cam_smooth_dist,
                    st.pole_cam_fov,
                    st.pole_cam_ceiling_z,
                    is_club
                );
            }
        }
    } else if st.pole_cam_id >= 0 || st.pole_cam_rendering {
        POLE_CAM_ACTIVE.store(false, Ordering::Release);
        if st.pole_cam_rendering {
            unsafe { script_cam_render_locked(false, true, 250) };
            st.pole_cam_rendering = false;
        }
        if st.pole_cam_id >= 0 {
            unsafe {
                script_cam_set_active_locked(st.pole_cam_id, false);
                script_cam_destroy_locked(st.pole_cam_id);
            }
            tracing::info!(
                "intimacy[pole-cam]: released native DEFAULT_SCRIPTED_CAMERA id={}",
                st.pole_cam_id
            );
            st.pole_cam_id = -1;
        }
        st.pole_cam_initialized = false;
    }

    // 5) Stream native anim dicts under live `scriptHandler` (`TLS + 0x1478 != 0`).
    //    Once loaded (`req.dict_loaded = true`), `pump_tid0_locked` dispatches
    //    `TASK_SCRIPTED_ANIMATION` safely at the `scrThread::UpdateAll` (`tid == 0`) barrier.
    if let Some(mut req) = st.anim_req {
        if !req.dispatched && !req.dict_loaded {
            let mut advance_to_next = false;
            if unsafe { has_current_script_handler_locked() } {
                if !req.dict_requested {
                    if !unsafe { does_anim_dict_exist_locked(req.dict_hash) } {
                        tracing::warn!(
                            "intimacy[dance]: anim dict '{}' ({:#010x}) not found in fwAnimManager — skipping to next move",
                            req.dict_name,
                            req.dict_hash
                        );
                        advance_to_next = true;
                    } else {
                        unsafe { request_anim_dict_locked(req.dict_hash) };
                        req.dict_requested = true;
                        req.requested_ms = now_ms;
                    }
                } else if unsafe { has_anim_dict_loaded_locked(req.dict_hash) } {
                    let clip_ptr = unsafe { get_anim_clip_locked(req.dict_hash, req.clip_hash) };
                    if clip_ptr == 0 {
                        tracing::warn!(
                            "intimacy[dance]: clip '{}' ({:#010x}) missing inside dict '{}' — skipping to next move",
                            req.clip_name,
                            req.clip_hash,
                            req.dict_name
                        );
                        advance_to_next = true;
                    } else {
                        req.dict_loaded = true;
                        HAS_TID0_WORK.store(true, Ordering::Release);
                    }
                } else if now_ms.saturating_sub(req.requested_ms) >= 2_500 {
                    tracing::warn!(
                        "intimacy[dance]: timed out streaming dict '{}' — skipping to next move",
                        req.dict_name
                    );
                    advance_to_next = true;
                }
            }
            if advance_to_next {
                let rem = req.attempts_remaining.saturating_sub(1);
                if rem > 0 {
                    let bank = match st.dance_mode {
                        DanceMode::Pole { .. } => POLE_MOVES,
                        DanceMode::StreetTwerk => TWERK_MOVES,
                        DanceMode::None => &[],
                    };
                    if !bank.is_empty() {
                        st.move_idx = (st.move_idx + 1) % bank.len();
                        let mv = bank[st.move_idx];
                        st.anim_req = Some(AnimRequest {
                            dict_hash: mv.resolved_dict_hash(),
                            clip_hash: joaat32(mv.clip),
                            label: mv.label,
                            dict_name: mv.dict,
                            clip_name: mv.clip,
                            looping: mv.looping,
                            requested_ms: now_ms,
                            dispatched_ms: 0,
                            dict_requested: false,
                            dict_loaded: false,
                            dispatched: false,
                            attempts_remaining: rem,
                        });
                    } else {
                        st.anim_req = None;
                    }
                } else {
                    tracing::warn!("intimacy[dance]: exhausted all clips in bank without a live match");
                    st.anim_req = None;
                }
            } else {
                st.anim_req = Some(req);
            }
        } else if req.dispatched
            && !req.looping
            && matches!(st.dance_mode, DanceMode::Pole { .. })
            && now_ms.saturating_sub(req.dispatched_ms) >= 500
        {
            if let Some(player) = local_player_ped() {
                if !unsafe { is_script_task_active_locked(player, TASK_ID_SCRIPTED_ANIM) } {
                    let next_idx = (st.move_idx + 1) % POLE_MOVES.len();
                    tracing::info!(
                        "intimacy[pole]: non-looping move '{}' finished -> auto-advancing to '{}'",
                        req.label,
                        POLE_MOVES[next_idx].label
                    );
                    st.move_idx = next_idx;
                    queue_move_anim(&mut st, now_ms);
                }
            }
        }
    }

    // 7) Real Persisted Cash Payout (`CInventory::AddItemAutoResolve` + deferred native HUD refresh!)
    if st.pending_payout_usd > 0 {
        let amt = st.pending_payout_usd;
        st.pending_payout_usd = 0;
        let res = unsafe { add_player_cash_locked(amt) };
        play_text_alert_sound();
        if let Some(r) = res {
            st.pending_cash_verify = Some(PendingEscortCashVerify {
                before: r.before,
                added_usd: amt,
                op_id: r.op_id,
                verify_at_ms: now_ms.saturating_add(450),
            });
            let display_bal = if r.before.is_sp_inv {
                r.after_immediate.sp_96f2.max(r.before.sp_96f2 + amt as i64)
            } else {
                r.after_immediate.total.max(r.before.total + amt as i64)
            };
            undress::request_toast(
                "ESCORT PAYOUT",
                &format!("Client paid you +${amt} (Cash: ${display_bal})"),
                4.5,
            );
        } else {
            tracing::warn!("intimacy[escort]: add_player_cash_locked(+${amt}) returned None");
        }
    }

    // 7a) Deferred post-commit cash verification & native HUD cash refresh (~450ms after async
    //     `CInventory::AddItemAutoResolve`, matching `bootycall.rs` so the top-right cash counter
    //     updates once the transaction commits and logs the verified delta).
    if let Some(pv) = st.pending_cash_verify {
        if now_ms >= pv.verify_at_ms {
            st.pending_cash_verify = None;
            if local_player_ped().is_some_and(is_ped_live) {
                unsafe { refresh_native_hud_cash_locked() };
                if let Some(after) = unsafe { snapshot_player_cash_locked() } {
                    let d_wallet = after.sp_96f2 - pv.before.sp_96f2;
                    let d_total = after.total - pv.before.total;
                    tracing::info!(
                        "intimacy[cash]: verified escort payout (+${}, op_id=0x{:08X}): Wallet {} -> {} (delta={:+}), total {} -> {} (delta={:+}) is_sp={}",
                        pv.added_usd,
                        pv.op_id,
                        pv.before.sp_96f2,
                        after.sp_96f2,
                        d_wallet,
                        pv.before.total,
                        after.total,
                        d_total,
                        after.is_sp_inv,
                    );
                }
            }
        }
    }

    // 7b) Clear Taxi/RydeMe player passenger-ride config flags on release/abort so Lucia's normal
    //     vehicle entry/stealing behavior is 100% restored after the escort ride ends.
    if st.pending_clear_player_ride_flags {
        st.pending_clear_player_ride_flags = false;
        if let Some(player) = local_player_ped() {
            unsafe {
                let _ = set_ped_config_flag_locked(player, 539, false);
                let _ = set_ped_passenger_opt_locked(player, 3, false, 1);
            }
        }
    }

    // 8) Dismiss the client and restore any vehicle locks, once Lucia is out of his parked car.
    let player_in_dismissed_car = st
        .pending_dismiss_client
        .zip(local_player_ped())
        .filter(|&((_, car), player)| is_player_in_client_car(player, car) && now_ms < st.player_exit_deadline_ms)
        .map(|((_, car), player)| (player, car));
    if let Some((player, car)) = player_in_dismissed_car {
        if !st.player_exit_requested {
            st.player_exit_requested = true;
            let ok = unsafe { task_leave_vehicle_locked(player, car, 0) };
            tracing::info!("intimacy[escort]: dismissed driver waits for Lucia to get out (ok={ok})");
        }
    } else if let Some((ped, veh)) = st.pending_dismiss_client.take() {
        let original_relationship = st.client_original_relationship.take().filter(|&hash| hash != 0);
        if veh != 0 && is_vehicle_live(veh) {
            unsafe {
                let _ = set_vehicle_lock_flag_locked(veh, 44, false);
                let _ = set_vehicle_exclusive_driver_locked(veh, None, 0);
                let _ = set_vehicle_individual_door_lock_locked(veh, 0, 1);
                let _ = set_vehicle_individual_door_lock_locked(veh, 1, 1);
            }
        }
        if is_ped_live(ped) && !is_ped_dead_or_dying(ped) {
            unsafe {
                if let Some(group) = local_player_ped()
                    .and_then(|player| crate::bootycall::resolve_player_group_locked(player).0)
                {
                    let _ = set_ped_never_leaves_group_locked(ped, &group, false);
                }
                let _ = remove_ped_from_group_locked(ped);
                let _ = set_ped_config_flag_locked(ped, 180, false);
            }
            if veh != 0 && is_vehicle_live(veh) {
                if is_client_in_car(ped, veh) {
                    unsafe {
                        let _ = clear_ped_tasks_real_locked(ped);
                        task_vehicle_drive_wander_locked(ped, veh, 15.0, DRIVING_MODE_TAXI);
                    }
                } else {
                    unsafe {
                        task_enter_vehicle_locked(ped, veh, 20_000, -1, 1.0, 0x1000);
                    }
                }
            } else {
                unsafe {
                    let _ = set_ped_blocking_non_temp_events_locked(ped, false);
                    // A mission or event that claimed a man on foot decides what he does next.
                    if veh != 0 || (crate::ambient::free_roam() && crate::ambient::is_unowned_locked(ped)) {
                        if let Some(relationship) = original_relationship {
                            let _ = set_ped_relationship_group_hash_locked(ped, relationship, true);
                        }
                        task_wander_standard_locked(ped, DEFAULT_NAVMESH_FINAL_HEADING, 0);
                    }
                }
            }
        }
    }

    // 9) Active Street Client AI Commands (`ClientApproaching`, `PullingOver`, `ClientWaiting`, `FollowToCar`, `DrivingToSpot`, `Parking`)
    let c_ped = st.client_ped;
    let c_veh = st.client_veh;
    if c_ped != 0 && !walk_up_lost(&st) && !is_client_lost(&st) {
        if !st.client_configured {
            st.client_configured = true;
            // Someone on foot gets his anatomy ready only after the player agrees to a deal.
            if c_veh != 0 {
                prepare_male_anatomy(c_ped);
            }
            let (rb, ra, blk) = unsafe {
                if c_veh != 0 {
                    let _ = unlock_vehicle_doors_locked(c_veh);
                }
                let rel = configure_escort_client_ped_locked(c_ped, true);
                // Keep Taxi driver config flag 180 = false while approaching/exiting/re-entering
                // (`d2601e252151e04b` `0x3d42a8`). Lock flag 44 stays off while he is out of the
                // driver seat so `CanPedEnterVehicle` never blocks him.
                let _ = set_ped_config_flag_locked(c_ped, 180, false);
                let _ = clear_ped_tasks_real_locked(c_ped);
                rel
            };
            st.client_original_relationship = Some(rb);
            tracing::info!(
                "intimacy[escort]: configured client ped={c_ped:#x} with Taxi neutral rel=0x{rb:08x}->0x{ra:08x} block_events={blk}"
            );
        }
        match st.solicit {
            SolicitPhase::ClientWalkingToPlayer | SolicitPhase::ClientWaiting | SolicitPhase::Negotiating
                if st.walk_up_handle.is_some() =>
            {
                if let Some(player) = local_player_ped() {
                    unsafe { follow_player_on_foot_locked(&mut st, c_ped, player, now_ms) };
                }
            }
            phase if phase == SolicitPhase::ClientApproaching || is_pulling_over(&st) => {
                let (speed_mps, slow_range_m, stop_range_m) = if phase == SolicitPhase::ClientApproaching {
                    (APPROACH_SPEED_MPS, 12.0, 3.5)
                } else {
                    (PULL_OVER_SPEED_MPS, 8.0, 2.0)
                };
                let driving = unsafe {
                    is_script_task_active_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                };
                if st.last_drive_cmd_ms == 0
                    || (!driving && now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_500)
                {
                    if st.last_drive_cmd_ms != 0 {
                        st.drive_refusals += 1;
                    }
                    st.last_drive_cmd_ms = now_ms;
                    let ok = unsafe {
                        task_vehicle_drive_to_coord_taxi_locked(
                            c_ped,
                            c_veh,
                            st.pullup_pos,
                            speed_mps,
                            DRIVING_MODE_TAXI,
                            0,
                            slow_range_m,
                            stop_range_m,
                        )
                    };
                    let st_after = unsafe {
                        get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                    };
                    tracing::info!(
                        "intimacy[escort]: Taxi TASK_VEHICLE_DRIVE_TO_COORD pullup client={c_ped:#x} veh={c_veh:#x} dest=({:.1},{:.1},{:.1}) ok={ok} status_0xCD={st_after}",
                        st.pullup_pos.x,
                        st.pullup_pos.y,
                        st.pullup_pos.z
                    );
                }
            }
            SolicitPhase::ClientWaiting | SolicitPhase::Negotiating => {
                if is_client_in_car(c_ped, c_veh) {
                    unsafe { hold_client_car_locked(&mut st, c_ped, c_veh, now_ms) };
                }
            }
            SolicitPhase::FollowToCar => {
                // Poll real the Xbox title `GET_SCRIPT_TASK_STATUS(..., 0x30)` (`0x044F_5070`) for both peds.
                let client_enter_st = unsafe {
                    get_script_task_status_locked(c_ped, TASK_ID_ENTER_VEHICLE)
                };
                let client_entering = matches!(client_enter_st, 0 | 1);
                st.client_enter_task_active = client_entering;

                let player_opt = local_player_ped();
                let player_enter_st = player_opt
                    .map(|p| unsafe { get_script_task_status_locked(p, TASK_ID_ENTER_VEHICLE) })
                    .unwrap_or(7);
                let player_entering = matches!(player_enter_st, 0 | 1);
                st.player_enter_task_active = player_entering;

                // If he is out of the car, he walks calmly (`speed = 1.0`) back to his driver seat
                // (`seat = -1`) using the Xbox title Taxi's exact driver re-entry flag `0x1000`
                // (`d2601e252151e04b` `0x3d4954`). Keep vehicle fully unlocked (`CARLOCK_UNLOCKED = 1`)
                // while he walks back so `CanPedEnterVehicle` never blocks him in neighborhood zones.
                let elapsed = now_ms.saturating_sub(st.client_entered_phase_ms);
                if !is_client_in_car(c_ped, c_veh) {
                    st.client_car_hold = None;
                    if st.driver_door_locked {
                        st.driver_door_locked = false;
                        unsafe {
                            let _ = set_vehicle_lock_flag_locked(c_veh, 44, false);
                            let _ = set_ped_config_flag_locked(c_ped, 180, false);
                        }
                    }
                    if elapsed >= 28_000 {
                        // Safeguard if door geometry truly blocked his walk-in: seat him in driver seat.
                        st.last_drive_cmd_ms = now_ms;
                        let ok = unsafe { set_ped_into_vehicle_locked(c_ped, c_veh, -1) };
                        tracing::info!(
                            "intimacy[escort]: client door-blocked safeguard SET_PED_INTO_VEHICLE(-1) ok={ok}"
                        );
                    } else if !client_entering
                        && (st.last_drive_cmd_ms == 0
                            || now_ms.saturating_sub(st.last_drive_cmd_ms) >= 3_000)
                    {
                        st.last_drive_cmd_ms = now_ms;
                        let ok = unsafe {
                            let _ = unlock_vehicle_doors_locked(c_veh);
                            task_enter_vehicle_locked(c_ped, c_veh, 20_000, -1, 1.0, 0x1000)
                        };
                        let st_after = unsafe {
                            get_script_task_status_locked(c_ped, TASK_ID_ENTER_VEHICLE)
                        };
                        st.client_enter_task_active = matches!(st_after, 0 | 1);
                        let d_to_veh = entity_world_pos(c_ped)
                            .zip(entity_world_pos(c_veh))
                            .map(|(cp, vp)| cp.dist_2d(vp))
                            .unwrap_or(-1.0);
                        let lock_st = vehicle_door_lock_state(c_veh).unwrap_or(99);
                        tracing::info!(
                            "intimacy[escort]: client walking back to driver seat ped={c_ped:#x} veh={c_veh:#x} d_veh={d_to_veh:.1}m lock={lock_st} ok={ok} status_0x30={client_enter_st}->{st_after}"
                        );
                    }
                } else if !client_entering {
                    unsafe { hold_client_car_locked(&mut st, c_ped, c_veh, now_ms) };
                }

                // If Lucia pressed `[Y / E] Get In Passenger Seat`, board front passenger seat (`seat = 0`)
                // via the game's real `TASK_ENTER_VEHICLE` (`0x0580_3700`, `tid = 0x30`, `flags = 0x41`).
                if st.pending_player_board_car {
                    st.pending_player_board_car = false;
                    if let Some(player) = player_opt {
                        if ped_current_vehicle(player) != Some(c_veh) && !player_entering {
                            if !st.taxi_ride_flags_applied {
                                st.taxi_ride_flags_applied = true;
                                unsafe {
                                    let _ = set_ped_config_flag_locked(player, 539, true);
                                    let _ = set_ped_passenger_opt_locked(player, 3, true, 1);
                                    let _ = set_vehicle_exclusive_driver_locked(c_veh, Some(c_ped), 0);
                                }
                            }
                            let ok = unsafe {
                                task_enter_vehicle_locked(player, c_veh, 20_000, 0, 1.0, 0x41)
                            };
                            let st_after = unsafe {
                                get_script_task_status_locked(player, TASK_ID_ENTER_VEHICLE)
                            };
                            st.player_enter_task_active = matches!(st_after, 0 | 1);
                            tracing::info!(
                                "intimacy[escort]: Lucia boarding front passenger seat veh={c_veh:#x} ok={ok} status_0x30={player_enter_st}->{st_after}"
                            );
                        }
                    }
                }
            }
            SolicitPhase::DrivingToSpot => {
                let (driver_opt, _) = find_vehicle_front_occupants(c_veh);
                let drive_st = unsafe {
                    get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                };
                let drive_active = matches!(drive_st, 0 | 1);
                if driver_opt == Some(c_ped)
                    && (st.last_drive_cmd_ms == 0
                        || (!drive_active && now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_500))
                {
                    st.last_drive_cmd_ms = now_ms;
                    let ok = unsafe {
                        task_vehicle_drive_to_coord_taxi_locked(
                            c_ped,
                            c_veh,
                            st.ride.spot,
                            16.0,
                            DRIVING_MODE_TAXI,
                            0,
                            20.0,
                            6.0,
                        )
                    };
                    let st_after = unsafe {
                        get_script_task_status_locked(c_ped, TASK_ID_VEHICLE_DRIVE_TO_COORD)
                    };
                    tracing::info!(
                        "intimacy[escort]: DrivingToSpot Taxi TASK_VEHICLE_DRIVE_TO_COORD dest=({:.1},{:.1},{:.1}) ok={ok} status_0xCD={drive_st}->{st_after}",
                        st.ride.spot.x,
                        st.ride.spot.y,
                        st.ride.spot.z
                    );
                }
            }
            SolicitPhase::Parking => {
                let (driver_opt, _) = find_vehicle_front_occupants(c_veh);
                if driver_opt == Some(c_ped) && st.last_drive_cmd_ms == 0 {
                    st.last_drive_cmd_ms = now_ms;
                    if let Some(vpos) = entity_world_pos(c_veh) {
                        let vyaw = entity_yaw(c_veh);
                        unsafe {
                            task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, PARK_IN_PLACE, 75.0, true);
                        }
                    }
                }
            }
            SolicitPhase::AtSecludedSpot => {
                let player_opt = local_player_ped();
                let player_in_veh = player_opt.and_then(ped_current_vehicle);
                let client_in_car = is_client_in_car(c_ped, c_veh);

                // Unlock Taxi lock flag 44 / exclusive-driver once arrived so Lucia & client can step out freely.
                if st.driver_door_locked {
                    st.driver_door_locked = false;
                    unsafe {
                        let _ = set_vehicle_lock_flag_locked(c_veh, 44, false);
                        let _ = set_vehicle_exclusive_driver_locked(c_veh, None, 0);
                        let _ = set_ped_config_flag_locked(c_ped, 180, false);
                    }
                }

                if st.spot_walked_out && player_in_veh.is_none() {
                    if client_in_car {
                        if !st.client_exited_car_cmd_sent
                            || now_ms.saturating_sub(st.last_drive_cmd_ms) >= 2_500
                        {
                            st.client_exited_car_cmd_sent = true;
                            st.last_drive_cmd_ms = now_ms;
                            let ok = unsafe {
                                let _ = clear_ped_tasks_real_locked(c_ped);
                                task_leave_vehicle_locked(c_ped, c_veh, 0)
                            };
                            tracing::info!(
                                "intimacy[escort]: AtSecludedSpot TASK_LEAVE_VEHICLE client={c_ped:#x} veh={c_veh:#x} ok={ok}"
                            );
                        }
                    } else if let Some(player) = player_opt {
                        unsafe { follow_player_on_foot_locked(&mut st, c_ped, player, now_ms) };
                    }
                } else if player_in_veh == Some(c_veh) && client_in_car {
                    if st.last_drive_cmd_ms == 0 {
                        st.last_drive_cmd_ms = now_ms;
                        if let Some(vpos) = entity_world_pos(c_veh) {
                            let vyaw = entity_yaw(c_veh);
                            unsafe {
                                task_vehicle_park_locked(c_ped, c_veh, vpos, vyaw, PARK_IN_PLACE, 90.0, true);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // Clear HAS_SCRIPT_WORK only when completely idle and all hook_unlock queues drained.
    sync_active_atomic(&st);
    sync_tid0_work_atomic(&st);
    let still_busy = st.prompts_dirty
        || st.pending_pole_renudge_at_ms != 0
        || st.pending_payout_usd > 0
        || st.pending_cash_verify.is_some()
        || st.pending_dismiss_client.is_some()
        || st.anim_req.is_some_and(|r| {
            (!r.dispatched && !r.dict_loaded)
                || (r.dispatched && !r.looping && matches!(st.dance_mode, DanceMode::Pole { .. }))
        })
        || matches!(st.dance_mode, DanceMode::Pole { .. })
        || st.pole_cam_id >= 0
        || st.pole_cam_rendering
        || st.solicit != SolicitPhase::Idle
        || (st.desired_objective.is_none() && !st.last_objective_sent.is_empty())
        || (st.desired_blip_pos.is_none() && st.blip_handle != 0);
    HAS_SCRIPT_WORK.store(still_busy, Ordering::Release);
}

/// Safe main-thread (`scrThread::UpdateAll`, `tid == 0`, zero parallel ped-task workers running)
/// executor for all player `aiTaskTree` and entity-transform natives (`STOP_ANIM_TASK`,
/// `TASK::CLEAR_PED_TASKS`, `TASK::CLEAR_PED_TASKS_IMMEDIATELY`, `TASK_SCRIPTED_ANIMATION`, and
/// pole dismount `SET_ENTITY_COORDS`).
///
/// Extracts pending commands under `STATE`, immediately releases `STATE`, invokes the game natives
/// while holding `RVA_NATIVES_LOCK` (with zero mutexes held across engine calls), and briefly
/// re-acquires `STATE` only to commit the result.
pub unsafe fn pump_tid0_locked(now_ms: u64) {
    let (stop_anim, clear_tasks, force_idle, pole_exit, dispatch_job) = {
        let Ok(mut st) = STATE.lock() else {
            return;
        };
        let stop_anim = st.pending_stop_anim.take();
        let clear_tasks = st.pending_clear_player_tasks;
        st.pending_clear_player_tasks = false;
        let force_idle = st.pending_clear_force_idle;
        st.pending_clear_force_idle = false;
        let pole_exit = st.pending_pole_exit.take();
        let dispatch_job = st
            .anim_req
            .filter(|r| !r.dispatched && r.dict_loaded)
            .map(|r| (r, st.dance_mode, st.move_idx));
        (stop_anim, clear_tasks, force_idle, pole_exit, dispatch_job)
    };

    // 1) Stop previous scripted anim cleanly at `tid == 0`.
    if let Some((dict_hash, clip_hash)) = stop_anim {
        if let Some(player) = local_player_ped() {
            let ok = unsafe { stop_anim_task_locked(player, dict_hash, clip_hash, -4.0) };
            tracing::info!(
                "intimacy[dance]: tid0 STOP_ANIM_TASK(0x044E_C5A0) dict={dict_hash:#010x} clip={clip_hash:#010x} ok={ok}"
            );
        }
    }

    // 2) Flush player tasks cleanly at `tid == 0` (zero parallel ped-task worker race!).
    if clear_tasks {
        if let Some(player) = local_player_ped() {
            let ok_clr = unsafe { clear_ped_tasks_primary_locked(player, true, true, true, true) };
            let ok_imm = if force_idle {
                unsafe { clear_ped_tasks_immediately_real_locked(player, true) }
            } else {
                false
            };
            tracing::info!(
                "intimacy[dance]: tid0 CLEAR_PED_TASKS(0x044F_74C0)={ok_clr} CLEAR_PED_TASKS_IMMEDIATELY(0x01C9_7670,force_idle={force_idle})={ok_imm} ped={player:#x}"
            );
        }
    }

    // 3) Pole dismount step-off teleport safely at `tid == 0`.
    if let Some((pole_pos, exit_pos, exit_yaw)) = pole_exit {
        if let Some(player) = local_player_ped() {
            if let Some(cur_pos) = entity_world_pos(player) {
                let d_pole = cur_pos.dist_2d(pole_pos);
                if d_pole < 0.50 {
                    unsafe { set_entity_coords_locked(player, exit_pos, exit_yaw) };
                    tracing::info!(
                        "intimacy[pole]: tid0 dismount step-off (d_pole={d_pole:.3}m < 0.50m) -> exit=({:.3},{:.3},{:.3}) yaw={:.2}",
                        exit_pos.x,
                        exit_pos.y,
                        exit_pos.z,
                        exit_yaw
                    );
                } else {
                    tracing::info!(
                        "intimacy[pole]: tid0 clean dismount in-place (d_pole={d_pole:.3}m >= 0.50m)"
                    );
                }
            }
        }
    }

    // 4) Dispatch streamed dance clip via `TASK_SCRIPTED_ANIMATION` safely at `tid == 0`.
    let mut dispatch_outcome: Option<(u32, u32, bool, bool)> = None; // (dict, clip, ok, clip_missing)
    if let Some((req, dance_mode, move_idx)) = dispatch_job {
        if dance_mode != DanceMode::None {
            if let Some(player) = local_player_ped() {
                let clip_ptr = unsafe { get_anim_clip_locked(req.dict_hash, req.clip_hash) };
                if clip_ptr == 0 {
                    tracing::warn!(
                        "intimacy[dance]: tid0 clip '{}' ({:#010x}) missing inside dict '{}' — skipping to next move",
                        req.clip_name,
                        req.clip_hash,
                        req.dict_name
                    );
                    dispatch_outcome = Some((req.dict_hash, req.clip_hash, false, true));
                } else {
                    let ok = if let DanceMode::Pole {
                        pole_pos,
                        floor_z,
                        stand_yaw,
                        nudge_pos,
                        nudge_yaw,
                        ..
                    } = dance_mode
                    {
                        let mv = POLE_MOVES[move_idx % POLE_MOVES.len()];
                        let ey = stand_yaw + nudge_yaw;
                        let eff_yaw = ey.sin().atan2(ey.cos());
                        let clip_init_mover = unsafe { clip_initial_mover_pos_locked(clip_ptr) };
                        let (origin_pos, scene_yaw, use_extract) = compute_native_pole_origin(
                            pole_pos,
                            floor_z,
                            eff_yaw,
                            nudge_pos,
                            clip_init_mover,
                            mv,
                        );
                        let flags1 = ANIM_FLAG_OVERRIDE_PHYSICS
                            | ANIM_FLAG_USE_KINEMATIC_PHYSICS
                            | ANIM_FLAG_NOT_INTERRUPTABLE
                            | if req.looping { ANIM_FLAG_LOOPING } else { 0 }
                            | if use_extract {
                                ANIM_FLAG_EXTRACT_INITIAL_OFFSET
                            } else {
                                0
                            };
                        let ok = unsafe {
                            task_scripted_anim_at_origin_locked(
                                player,
                                req.dict_hash,
                                req.clip_hash,
                                -1,
                                flags1,
                                0,
                                0.30,
                                0.35,
                                origin_pos,
                                scene_yaw,
                            )
                        }
                        .is_some();
                        if ok {
                            tracing::info!(
                                "intimacy[pole]: native dispatch '{}' ({} / {}) loop={} extract={} flags1={:#x} clip_init={:?} origin=({:.3},{:.3},{:.3}) eff_yaw={:.1}deg scene_yaw={:.1}deg",
                                req.label,
                                req.dict_name,
                                req.clip_name,
                                req.looping,
                                use_extract,
                                flags1,
                                clip_init_mover.map(|v| (v.x, v.y, v.z)),
                                origin_pos.x,
                                origin_pos.y,
                                origin_pos.z,
                                eff_yaw.to_degrees(),
                                scene_yaw.to_degrees()
                            );
                        }
                        ok
                    } else {
                        let flags1 = if req.looping { ANIM_FLAG_LOOPING } else { 0 };
                        let ok = unsafe {
                            task_scripted_anim_locked(
                                player,
                                req.dict_hash,
                                req.clip_hash,
                                -1,
                                flags1,
                                0,
                                0.28,
                                0.35,
                            )
                        }
                        .is_some();
                        if ok {
                            tracing::info!(
                                "intimacy[dance]: playing native in-game clip '{}' ({} / {}) loop={}",
                                req.label,
                                req.dict_name,
                                req.clip_name,
                                req.looping
                            );
                        }
                        ok
                    };
                    dispatch_outcome = Some((req.dict_hash, req.clip_hash, ok, false));
                }
            }
        }
    }

    // 5) Commit dispatch result & recompute `HAS_TID0_WORK` under a brief lock.
    if let Ok(mut st) = STATE.lock() {
        if let Some((dict_hash, clip_hash, ok, clip_missing)) = dispatch_outcome {
            if let Some(mut req) = st.anim_req {
                if !req.dispatched && req.dict_hash == dict_hash && req.clip_hash == clip_hash {
                    if ok && st.dance_mode != DanceMode::None {
                        req.dispatched = true;
                        req.dispatched_ms = now_ms;
                        st.anim_req = Some(req);
                        st.active_anim = Some((dict_hash, clip_hash));
                        if matches!(st.dance_mode, DanceMode::Pole { .. }) {
                            st.pole_ground_next_ms = now_ms.saturating_add(360);
                            st.pole_ground_samples_left = 1;
                            if !req.looping {
                                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                            }
                        }
                    } else if clip_missing && st.dance_mode != DanceMode::None {
                        let rem = req.attempts_remaining.saturating_sub(1);
                        if rem > 0 {
                            let bank = match st.dance_mode {
                                DanceMode::Pole { .. } => POLE_MOVES,
                                DanceMode::StreetTwerk => TWERK_MOVES,
                                DanceMode::None => &[],
                            };
                            if !bank.is_empty() {
                                st.move_idx = (st.move_idx + 1) % bank.len();
                                let mv = bank[st.move_idx];
                                st.anim_req = Some(AnimRequest {
                                    dict_hash: mv.resolved_dict_hash(),
                                    clip_hash: joaat32(mv.clip),
                                    label: mv.label,
                                    dict_name: mv.dict,
                                    clip_name: mv.clip,
                                    looping: mv.looping,
                                    requested_ms: now_ms,
                                    dispatched_ms: 0,
                                    dict_requested: false,
                                    dict_loaded: false,
                                    dispatched: false,
                                    attempts_remaining: rem,
                                });
                                HAS_SCRIPT_WORK.store(true, Ordering::Release);
                            } else {
                                st.anim_req = None;
                            }
                        } else {
                            st.anim_req = None;
                        }
                    }
                }
            }
        }
        sync_tid0_work_atomic(&st);
    }
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spots_rank_off_street_then_quietest_then_nearest() {
        let spot = |x: f32, kind: SpotKind| SecludedSpot { pos: Vec3::new(x, 0.0, 0.0), kind };
        let (near_street, far_street) = (spot(110.0, SpotKind::Street), spot(-190.0, SpotKind::Street));
        let (lot, busy_lot) = (spot(180.0, SpotKind::ParkingRow), spot(-120.0, SpotKind::ParkingRow));
        let crowd = vec![busy_lot.pos; STREET_PARKING_PENALTY + 1];
        assert_eq!(
            rank_spots(Vec3::ZERO, vec![far_street, busy_lot, near_street, lot], &crowd),
            [lot, near_street, far_street, busy_lot]
        );
    }

    #[test]
    fn cars_side_by_side_form_a_parking_row_but_a_curbside_line_does_not() {
        let car = |x: f32, y: f32, forward_y: f32| ParkedCar {
            pos: Vec3::new(x, y, 0.0),
            forward: Vec3::new(0.0, forward_y, 0.0),
        };
        let parked = car(0.0, 0.0, 1.0);
        assert!(parked.is_side_by_side_with(car(2.8, 0.4, 1.0)));
        assert!(parked.is_side_by_side_with(car(-2.8, 0.0, -1.0)));
        assert!(!parked.is_side_by_side_with(car(0.0, 6.0, 1.0)));
        assert!(!parked.is_side_by_side_with(car(8.0, 0.0, -1.0)));
        assert!(!parked.is_side_by_side_with(parked));
    }

    #[test]
    fn curb_is_the_first_step_up_beside_the_lane() {
        let road = [Some(2.0), Some(1.99), Some(1.98), Some(1.97)];
        let sidewalk = [Some(2.12), Some(2.13)];
        assert_eq!(curb_distance(&[&road[..], &sidewalk[..]].concat()), Some(1.5));
        assert_eq!(curb_distance(&road), None);
        assert_eq!(curb_distance(&[Some(2.0), None, Some(2.12), Some(5.0)]), None);
    }

    #[test]
    fn test_only_cars_about_to_pass_near_the_player_count() {
        let car = Vec3::new(0.0, 0.0, 2.0);
        let north = Vec3::new(0.0, 2.0, 0.0);
        let point = passing_point(car, north, Vec3::new(12.0, 60.0, 3.0)).unwrap();
        assert!(point.dist(Vec3::new(0.0, 60.0, 2.0)) < 0.01);
        assert!(passing_point(car, north, Vec3::new(CLIENT_SIDE_RANGE_M + 1.0, 60.0, 3.0)).is_none());
        assert!(passing_point(car, north, Vec3::new(12.0, -60.0, 3.0)).is_none());
    }

    #[test]
    fn ride_arrives_near_a_spot_it_cannot_reach() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let mut ride = RideProgress::start(at(200.0), at(0.0), 0);
        ride.update(at(150.0), 100);
        assert!(!ride.has_arrived(at(150.0), true));
        ride.update(at(172.0), 200);
        assert!(!ride.has_arrived(at(172.0), false));
        assert!(ride.has_arrived(at(172.0), true));
        assert!(ride.has_arrived(at(160.0), false));
        assert!(!ride.has_arrived(at(185.0), false));
        assert!(ride.has_arrived(at(195.0), false));
    }

    #[test]
    fn ride_stall_ignores_paused_time_and_resets_on_progress() {
        let at = |x: f32| Vec3::new(x, 0.0, 0.0);
        let mut ride = RideProgress::start(at(200.0), at(0.0), 0);
        ride.update(at(0.0), 600_000);
        assert!(!ride.is_stuck() && !ride.is_overdue());
        for tick in 1..=40 {
            ride.update(at(1.0), 600_000 + tick * 500);
        }
        assert!(ride.is_stuck());
        ride.update(at(10.0), 620_500);
        assert!(!ride.is_stuck());
    }

    #[test]
    fn roadside_notice_checks_outfit_delays_and_exact_odds() {
        use TrafficScan::{PassingOnly, PassingThenParked};
        let mut st = EscortState::new();
        for (outfit, wait, chance, parked) in [
            (SoloOutfitStage::Clothed, 6_500, 12, 18_000),
            (SoloOutfitStage::TopOff, 4_000, 28, 12_000),
            (SoloOutfitStage::FullNude, 2_000, 45, 8_000),
        ] {
            st.solo_outfit = outfit;
            st.start_soliciting(0);
            assert_eq!(st.traffic_scan(wait - 1, |_| panic!("early roll")), None);
            for roll in 0..100 {
                st.start_soliciting(0);
                assert_eq!(st.traffic_scan(wait, |_| roll), (roll < chance).then_some(PassingOnly));
            }
            st.start_soliciting(0);
            assert_eq!(st.traffic_scan(parked - 1, |_| 0), Some(PassingOnly));
            st.start_soliciting(0);
            assert_eq!(st.traffic_scan(parked, |_| chance), None);
            assert_eq!(st.traffic_scan(parked + 600, |_| 0), Some(PassingThenParked));
        }
    }

    #[test]
    fn changing_outfit_keeps_time_but_resuming_solicitation_restarts_it() {
        let mut st = EscortState::new();
        st.start_soliciting(10_000);
        assert_eq!(st.traffic_scan(13_400, |_| panic!("early roll")), None);
        st.solo_outfit = SoloOutfitStage::TopOff;
        assert_eq!(st.traffic_scan(14_000, |_| 28), None);
        st.solo_outfit = SoloOutfitStage::FullNude;
        assert_eq!(st.traffic_scan(14_599, |_| panic!("duplicate roll")), None);
        assert_eq!(st.traffic_scan(14_600, |_| 28), Some(TrafficScan::PassingOnly));
        st.start_soliciting(20_000);
        assert_eq!(st.traffic_scan(21_400, |_| panic!("stale wait")), None);
        assert_eq!(st.traffic_scan(22_000, |_| 0), Some(TrafficScan::PassingOnly));
    }

    #[test]
    fn catalog_matches_50pct_save_apartment_stripper_pole() {
        assert!(is_catalog_stripper_pole(0x3224_D252_8650_0794));
        assert!(!is_catalog_stripper_pole(0));
        assert!(!is_catalog_stripper_pole(0x1234_5678_9ABC_DEF0));
    }

    #[test]
    fn walk_up_release_clears_handoff_and_never_dismisses_a_lost_man() {
        for phase in [SolicitPhase::ClientWalkingToPlayer, SolicitPhase::ClientWaiting,
                      SolicitPhase::AtSecludedSpot, SolicitPhase::InScene, SolicitPhase::PayoutAndDismiss] {
            for declined in [true, false] {
                let mut st = EscortState::new();
                st.solicit = phase;
                st.client_ped = 123;
                st.walk_up_handle = Some(42);
                st.walk_up_launch_ready = true;
                st.pending_launch_scene = Some(None);
                release_client_inner(&mut st, declined, 1000);
                assert_eq!(st.client_ped, 0);
                assert_eq!(st.walk_up_handle, None);
                assert!(st.pending_dismiss_client.is_none());
                assert!(!st.walk_up_launch_ready && st.pending_launch_scene.is_none());
                assert_eq!(st.ambient_declined_peds.is_cooled_down(42, 1001), declined);
            }
        }
        for (phase, exit_deadline_ms) in [
            (SolicitPhase::Negotiating, 1000 + PLAYER_EXIT_LIMIT_MS),
            (SolicitPhase::DrivingToSpot, 0),
        ] {
            let mut driver = EscortState::new();
            driver.solicit = phase;
            driver.client_ped = 123;
            driver.client_veh = 456;
            release_client_inner(&mut driver, true, 1000);
            assert_eq!(driver.pending_dismiss_client, Some((123, 456)));
            assert_eq!(driver.player_exit_deadline_ms, exit_deadline_ms);
        }
    }

    #[test]
    fn ambient_deals_skip_the_car_and_driver_deals_keep_it() {
        assert_eq!(accepted_client_phase(true), SolicitPhase::AtSecludedSpot);
        assert_eq!(accepted_client_phase(false), SolicitPhase::FollowToCar);
    }

    #[test]
    fn geometric_indoor_pole_accepts_brass_poles_and_rejects_furniture() {
        // Real floor-to-ceiling dance pole: 0.14m x 0.14m x 3.1m upright
        assert!(is_geometric_indoor_pole(
            Vec3::new(-0.07, -0.07, 0.0),
            Vec3::new(0.07, 0.07, 3.10),
            1.0
        ));
        // Rejects couch (wide), lamp (too short), tilted prop
        assert!(!is_geometric_indoor_pole(
            Vec3::new(-1.1, -0.4, 0.0),
            Vec3::new(1.1, 0.4, 0.9),
            1.0
        ));
        assert!(!is_geometric_indoor_pole(
            Vec3::new(-0.10, -0.10, 0.0),
            Vec3::new(0.10, 0.10, 1.40),
            1.0
        ));
        assert!(!is_geometric_indoor_pole(
            Vec3::new(-0.07, -0.07, 0.0),
            Vec3::new(0.07, 0.07, 3.10),
            0.80
        ));
    }

    #[test]
    fn pole_stand_transform_anchors_grips_on_pole_axis_and_exits_safely() {
        let pole = Vec3::new(10.0, 20.0, 5.0);
        let player = Vec3::new(10.0, 18.5, 5.965); // Approaching from south (-Y)
        let mv = POLE_MOVES[0]; // Pole Pose B (High): grip_right=0.0, grip_fwd=+0.36
        let (anchor, yaw, exit_pos, exit_yaw) = compute_pole_transforms(pole, 5.0, player, mv);
        // Facing north (+Y) => yaw == 0.0, fwd == (0, +1), right == (+1, 0)
        assert!(yaw.abs() < 1e-4);
        assert!(exit_yaw.abs() < 1e-4);
        // Lucia stands back by grip_fwd so her gripping hands land dead-center on pole (10, 20)
        // and starts grounded at `floor_z + PED_STANDING_HALF_HEIGHT + mv.base_z_offset`.
        assert!((anchor.x - (10.0 - mv.grip_right)).abs() < 1e-4);
        assert!((anchor.y - (20.0 - mv.grip_fwd)).abs() < 1e-4);
        assert!((anchor.z - (5.0 + PED_STANDING_HALF_HEIGHT + mv.base_z_offset)).abs() < 1e-4);
        // Verify arbitrary approach directions (all quadrants) still land gripping hand on pole axis
        for deg in [0.0f32, 37.0, 90.0, 145.0, 180.0, -125.0, -63.0] {
            let rad = deg.to_radians();
            let approach = Vec3::new(pole.x + rad.cos() * 1.4, pole.y + rad.sin() * 1.4, 5.965);
            for &m in POLE_MOVES {
                let (anc, y, _, _) = compute_pole_transforms(pole, 5.0, approach, m);
                let (sy, cy) = y.sin_cos();
                let grip_x = anc.x + cy * m.grip_right - sy * m.grip_fwd;
                let grip_y = anc.y + sy * m.grip_right + cy * m.grip_fwd;
                assert!((grip_x - pole.x).abs() < 1e-4, "move={} deg={deg}", m.label);
                assert!((grip_y - pole.y).abs() < 1e-4, "move={} deg={deg}", m.label);
            }
        }
        // Safe grounded exit clear of pole on south approach side
        assert!((exit_pos.x - 10.0).abs() < 1e-4);
        assert!((exit_pos.y - (20.0 - POLE_EXIT_STANDOFF_M)).abs() < 1e-4);
        assert!((exit_pos.z - (5.0 + PED_STANDING_HALF_HEIGHT)).abs() < 1e-4);
        // Composite apartment lounge pole uses exact levels.rpf cylinder center, not rug AABB
        let apt_mid = pole_local_cylinder_center(
            APT_LOUNGE_POLE_TIDY_KEY,
            Vec3::new(-3.0, -1.96, -1.44),
            Vec3::new(2.83, 2.38, 1.43),
        );
        assert!((apt_mid.x - 0.1163).abs() < 1e-4);
        assert!((apt_mid.y - 0.2332).abs() < 1e-4);
    }

    #[test]
    fn dance_banks_have_unique_valid_native_clip_names() {
        assert_eq!(POLE_MOVES.len(), 13);
        assert!(TWERK_MOVES.len() >= 4);
        let lucia_practice = POLE_MOVES
            .iter()
            .find(|m| m.clip == "pole_dance_practice_lucia")
            .expect("Lucia's native apartment pole practice clip must be present");
        assert_eq!(lucia_practice.resolved_dict_hash(), 0x3059_5318);
        assert_eq!(joaat32(lucia_practice.clip), 0x9411_FEF2);
        for (i, mv) in POLE_MOVES.iter().enumerate() {
            if !mv.looping {
                let next = POLE_MOVES[(i + 1) % POLE_MOVES.len()];
                assert!(
                    next.looping,
                    "non-looping pole spin '{}' must auto-advance into a looping pose",
                    mv.label
                );
            }
        }
        for mv in POLE_MOVES.iter().chain(TWERK_MOVES.iter()) {
            assert!(!mv.dict.is_empty() && !mv.clip.is_empty());
            assert_ne!(mv.resolved_dict_hash(), 0);
            assert_ne!(joaat32(mv.clip), 0);
            assert!(!mv.dict.contains("vip_pole_dancer@pose_x"));
            assert!(!mv.dict.contains("delights@single_pole_dancer"));
            assert!(!mv.clip.contains("e_low_base"));
            assert_eq!(mv.base_z_offset, 0.0, "move={} must anchor at standing height", mv.label);
        }
    }

    #[test]
    fn native_pole_origin_uses_extract_offset_when_clip_has_mover_and_falls_back_cleanly() {
        let pole = Vec3::new(-684.627, 1218.644, 4.487);
        let floor_z = 3.087;
        let nudge = Vec3::new(0.05, -0.02, 0.01);
        let mv = POLE_MOVES[0]; // Pose B (High)

        // Deck-origin authored clip (`m.z >= 0.45`, e.g. Pose B High): anchors at `floor_z` with
        // extract=true, and rotates `scene_yaw` so `clip_init.xy` lands directly on the open `away` ray!
        let m_pose_b = Vec3::new(0.1585, 0.3726, 0.8829);
        for deg in [-135.0f32, -45.0, 0.0, 60.0, 123.6, 180.0] {
            let eff_yaw = deg.to_radians();
            let (orig, scene_yaw, extract) = compute_native_pole_origin(
                pole,
                floor_z,
                eff_yaw,
                nudge,
                Some(m_pose_b),
                mv,
            );
            assert!(extract);
            assert!((orig.x - (pole.x + nudge.x)).abs() < 1e-4);
            assert!((orig.y - (pole.y + nudge.y)).abs() < 1e-4);
            assert!((orig.z - (floor_z + nudge.z)).abs() < 1e-4);
            let (s, c) = scene_yaw.sin_cos();
            let rx = c * m_pose_b.x - s * m_pose_b.y;
            let ry = s * m_pose_b.x + c * m_pose_b.y;
            let rlen = m_pose_b.x.hypot(m_pose_b.y);
            let (sy, cy) = eff_yaw.sin_cos();
            // Expected open-space `away = (+sin(eff_yaw), -cos(eff_yaw)) * rlen`
            assert!((rx - sy * rlen).abs() < 1e-3, "deg={deg} rx={rx} exp={}", sy * rlen);
            assert!((ry - (-cy * rlen)).abs() < 1e-3, "deg={deg} ry={ry} exp={}", -cy * rlen);
        }

        // Standing-origin authored clip (`|xy| > 0.02`, `m.z ~ 0.0`): anchors at `floor_z + 0.965` with extract=true
        let (orig_stand, _, extract_stand) = compute_native_pole_origin(
            pole,
            floor_z,
            0.0,
            Vec3::ZERO,
            Some(Vec3::new(0.0, -0.36, 0.0)),
            mv,
        );
        assert!(extract_stand);
        assert!((orig_stand.z - (floor_z + PED_STANDING_HALF_HEIGHT)).abs() < 1e-4);

        // Floor-lying clip (`m.z = -0.50 < 0.45`): stays relative to standing height so it never sinks below floor
        let (orig_low, _, extract_low) = compute_native_pole_origin(
            pole,
            floor_z,
            0.0,
            Vec3::ZERO,
            Some(Vec3::new(0.0, -0.25, -0.50)),
            mv,
        );
        assert!(extract_low);
        assert!((orig_low.z - (floor_z + PED_STANDING_HALF_HEIGHT)).abs() < 1e-4);

        // Scenario base clip with zero horizontal mover `(0, 0, 1.0)` (verified on
        // `ambient@scenarios@prop@stripperpole` base clips): falls back to calibrated grip anchor
        // with extract=false so hands still land on the pole axis.
        let (orig_zero, yaw_zero, extract_zero) = compute_native_pole_origin(
            pole,
            floor_z,
            0.75,
            Vec3::ZERO,
            Some(Vec3::new(0.0, 0.0, 1.0)),
            mv,
        );
        assert!(!extract_zero);
        assert!((yaw_zero - 0.75).abs() < 1e-4);
        let expected_anchor = compute_pole_move_anchor(pole, floor_z, 0.75, mv.grip_right, mv.grip_fwd, 0.0);
        assert!((orig_zero.x - expected_anchor.x).abs() < 1e-4);
        assert!((orig_zero.y - expected_anchor.y).abs() < 1e-4);

        // Room-scale story cutscene mover WITHOUT `scene_pole_local` (`|xy| > 0.85`):
        // safely falls back to pole anchor instead of teleporting Lucia into an apartment wall!
        let (_, _, extract_far) = compute_native_pole_origin(
            pole,
            floor_z,
            0.0,
            Vec3::ZERO,
            Some(Vec3::new(2.1, -1.9, 0.90)),
            mv,
        );
        assert!(!extract_far);

        // Room-origin vignette WITH verified `scene_pole_local` (`Lucia Pole Practice`,
        // `scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction`): maps `P_local` dead-center
        // onto ANY target pole (apartment OR Jack of Hearts stage) with `extract=true`, and places
        // Lucia's frame-0 position cleanly on the open `away` ray at exact standing height!
        let lucia_mv = POLE_MOVES
            .iter()
            .find(|m| m.clip == "pole_dance_practice_lucia")
            .unwrap();
        assert_eq!(
            lucia_mv.dict,
            "scripted@safehouse@vig@ch3@ig1_stripper_pole_interaction"
        );
        assert_eq!(joaat32(lucia_mv.dict), 0x3059_5318);
        let p_local = lucia_mv.scene_pole_local.unwrap();
        let m_lucia = Vec3::new(-1.6188282, 2.215932, -0.8087859);
        let rel_len = (m_lucia.x - p_local[0]).hypot(m_lucia.y - p_local[1]);
        for deg in [-135.0f32, -50.18, 0.0, 45.0, 132.9, 180.0] {
            let eff_yaw = deg.to_radians();
            let (orig, scene_yaw, extract) = compute_native_pole_origin(
                pole,
                floor_z,
                eff_yaw,
                nudge,
                Some(m_lucia),
                *lucia_mv,
            );
            assert!(extract);
            let (s, c) = scene_yaw.sin_cos();
            // 1) Authored pole `P_local` maps dead-center onto `pole + nudge` (at `floor_z + nudge.z`)!
            let mapped_pole_x = orig.x + c * p_local[0] - s * p_local[1];
            let mapped_pole_y = orig.y + s * p_local[0] + c * p_local[1];
            let mapped_pole_z = orig.z + p_local[2];
            assert!((mapped_pole_x - (pole.x + nudge.x)).abs() < 1e-3);
            assert!((mapped_pole_y - (pole.y + nudge.y)).abs() < 1e-3);
            assert!((mapped_pole_z - (floor_z + nudge.z)).abs() < 1e-3);
            // 2) Frame-0 Lucia lands along `away = (+sin(eff_yaw), -cos(eff_yaw)) * rel_len`!
            let w0_x = orig.x + c * m_lucia.x - s * m_lucia.y;
            let w0_y = orig.y + s * m_lucia.x + c * m_lucia.y;
            let w0_z = orig.z + m_lucia.z;
            let (sy, cy) = eff_yaw.sin_cos();
            assert!(((w0_x - (pole.x + nudge.x)) - sy * rel_len).abs() < 1e-3);
            assert!(((w0_y - (pole.y + nudge.y)) - (-cy * rel_len)).abs() < 1e-3);
            assert!((w0_z - (floor_z + nudge.z + 0.9442)).abs() < 0.01);
        }
    }

    #[test]
    fn pole_ground_z_adjustment_snaps_floating_or_sunken_feet_without_breaking_floor_or_aerial_poses() {
        let floor_z = 2.86;
        // Standing flush on floor (toes ~0.04m above floor) -> no adjustment
        assert_eq!(
            compute_pole_ground_z_adjustment(floor_z, Some(floor_z + 0.04), Some(floor_z + 0.11), Some(floor_z + 1.20)),
            0.0
        );
        // Floating 18cm above floor -> nudges down by -0.18m
        let dz_float = compute_pole_ground_z_adjustment(
            floor_z,
            Some(floor_z + 0.215),
            Some(floor_z + 0.285),
            Some(floor_z + 1.35),
        );
        assert!((dz_float - (-0.18)).abs() < 1e-3, "dz_float={dz_float}");
        // Sunken 10cm below floor -> lifts up by +0.10m
        let dz_sunk = compute_pole_ground_z_adjustment(
            floor_z,
            Some(floor_z - 0.065),
            Some(floor_z + 0.01),
            Some(floor_z + 1.00),
        );
        assert!((dz_sunk - 0.10).abs() < 1e-3, "dz_sunk={dz_sunk}");
        // Elevated crouched/flourish clip (e.g. Delights Pole Flourish: toe +0.40m, foot +0.50m)
        // is smoothly brought down flush onto floor_z instead of floating in mid-air.
        let dz_delights = compute_pole_ground_z_adjustment(
            floor_z,
            Some(floor_z + 0.40),
            Some(floor_z + 0.50),
            Some(floor_z + 0.62),
        );
        assert!((dz_delights - (-0.365)).abs() < 1e-3, "dz_delights={dz_delights}");
        // Floor-hand pose (Pose A High: left hand resting at +0.05m above floor) -> no adjustment
        assert_eq!(
            compute_pole_ground_z_adjustment(floor_z, Some(floor_z + 0.30), Some(floor_z + 0.35), Some(floor_z + 0.05)),
            0.0
        );
        // High aerial climb (>0.65m above floor) -> untouched
        assert_eq!(
            compute_pole_ground_z_adjustment(floor_z, Some(floor_z + 0.85), Some(floor_z + 0.92), Some(floor_z + 1.70)),
            0.0
        );
    }

    #[test]
    fn open_pole_yaw_preserves_open_approach_and_rotates_away_from_blocked_stage_edge() {
        // Open preferred angle is preserved verbatim
        let kept = select_open_pole_yaw(0.5, |_| true);
        assert!((kept - 0.5).abs() < 1e-4);
        // Blocked front-edge cone (-25..+25 deg around 0.0) rotates cleanly to nearest open angle (+30 deg)
        let rotated = select_open_pole_yaw(0.0, |y| y.abs() > 25.0f32.to_radians());
        assert!((rotated - 30.0f32.to_radians()).abs() < 1e-3, "rotated={rotated}");
    }

    #[test]
    fn snapped_stage_pole_cache_merges_same_cylinder_and_keeps_distinct_poles() {
        let mut cache = Vec::new();
        upsert_snapped_stage_pole(&mut cache, Vec3::new(-684.57, 1218.83, 4.26), 2.86, 0.025);
        upsert_snapped_stage_pole(&mut cache, Vec3::new(-684.58, 1218.84, 4.26), 2.86, 0.025);
        assert_eq!(cache.len(), 1);
        upsert_snapped_stage_pole(&mut cache, Vec3::new(-681.57, 1217.62, 4.26), 2.86, 0.025);
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn flat_pole_floor_z_rejects_coffee_table_and_couch_hits() {
        // Apartment floor at 3.20m; glass coffee table top at +0.45m (3.65m), couch cushion at +0.48m
        let player_floor_z = 3.20;
        let z = select_flat_pole_floor_z(player_floor_z, &[3.65, 3.68, 3.21, 3.19]);
        assert!((z - 3.20).abs() < 1e-4, "must reject coffee table/couch and average true floor hits, got {z}");

        // Even if ALL surrounding probes hit elevated furniture around the pole, fall back cleanly
        // to `player_floor_z` instead of floating Lucia 45cm in the air!
        let z_all_high = select_flat_pole_floor_z(player_floor_z, &[3.65, 3.70, 3.55]);
        assert!((z_all_high - player_floor_z).abs() < 1e-4, "all-high fallback got {z_all_high}");

        // Drop-off/basement ray (< player_floor_z - 0.22m) is also rejected
        let z_drop = select_flat_pole_floor_z(player_floor_z, &[1.10, 3.205, 3.65]);
        assert!((z_drop - 3.205).abs() < 1e-4, "drop-off hit should be rejected, got {z_drop}");

        // Verify calibrated native grip on Pose C (Low)
        let pose_c = POLE_MOVES.iter().find(|m| m.clip == "c_low_base_ped_00").unwrap();
        assert!((pose_c.grip_right - 0.21).abs() < 1e-4);
        assert!((pose_c.grip_fwd - (-0.10)).abs() < 1e-4);
    }

    #[test]
    fn pole_script_cam_pose_frames_high_climb_below_canopy_at_natural_distance() {
        let floor_z = 2.86;
        let ceiling_z = 5.30; // Low Jack of Hearts overhead canopy
        let focus = Vec3::new(-684.57, 1218.84, floor_z + 1.85); // Climbed high up pole (4.71m)
        let dist = 1.80;
        let pos = compute_pole_script_cam_pose(focus, floor_z, ceiling_z, 0.5, 0.45, dist);
        assert!(pos.z <= ceiling_z - 0.299, "cam_z={} exceeded ceiling!", pos.z);
        assert!(pos.z >= floor_z + 0.45);
        assert!((pos.dist(focus) - dist).abs() < 0.05, "dist={}", pos.dist(focus));
        // Natural indoor framing stays within 1.15m..2.45m even if extreme dist is passed
        let far = compute_pole_script_cam_pose(focus, floor_z, floor_z + 4.80, 0.0, 0.05, 5.0);
        assert!(far.dist(focus) <= 2.46);
    }
}
