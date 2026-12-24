use crate::auth::{Decision, Role};
use crate::handlers::{
	admin as admin_handlers, admin_base as base_handlers, admin_reports as report_handlers, auth,
	counselor as counselor_handlers, student as student_handlers, teacher as teacher_handlers,
};
use crate::middleware::auth::{authenticate, require_role};
use axum::extract::DefaultBodyLimit;
use axum::middleware::{from_fn, from_fn_with_state};
use axum::routing::{delete, get, patch, post, put};
use axum::{Extension, Router};

use crate::API_PREFIX;
use crate::handlers;
use crate::middleware::logging::log_requests;
use crate::state::AppState;

pub(crate) fn router(state: AppState) -> Router
{
	let health_path = format!("{API_PREFIX}/health");
	let ready_path = format!("{API_PREFIX}/ready");

	let admin = Router::new()
		.route("/admin/registrations", get(auth::pending))
		.route(
			"/admin/registrations/{uid}/approve",
			post(auth::review).layer(Extension(Decision::Approve)),
		)
		.route(
			"/admin/registrations/{uid}/reject",
			post(auth::review).layer(Extension(Decision::Reject)),
		)
		.route(
			"/admin/people",
			get(admin_handlers::list_people).post(admin_handlers::create_person),
		)
		.route("/admin/people/{uid}", patch(admin_handlers::update_person))
		.route(
			"/admin/people/{uid}/disable",
			post(admin_handlers::disable_person),
		)
		.route(
			"/admin/people/{uid}/reset-password",
			post(admin_handlers::reset_password),
		)
		.route("/admin/rights", get(admin_handlers::list_rights))
		.route(
			"/admin/rights/{admin_id}/{resource_type}",
			put(admin_handlers::set_right),
		)
		.route(
			"/admin/courses",
			get(admin_handlers::list_courses).post(admin_handlers::create_course),
		)
		.route(
			"/admin/courses/{code}",
			patch(admin_handlers::update_course).delete(admin_handlers::delete_course),
		)
		.route(
			"/admin/majors",
			get(base_handlers::list_majors).post(base_handlers::create_major),
		)
		.route(
			"/admin/majors/{mid}",
			patch(base_handlers::update_major).delete(base_handlers::delete_major),
		)
		.route(
			"/admin/cohorts",
			get(base_handlers::list_cohorts).post(base_handlers::create_cohort),
		)
		.route(
			"/admin/cohorts/{cid}",
			patch(base_handlers::update_cohort).delete(base_handlers::delete_cohort),
		)
		.route(
			"/admin/terms",
			get(base_handlers::list_terms).post(base_handlers::create_term),
		)
		.route(
			"/admin/terms/{tid}",
			patch(base_handlers::update_term).delete(base_handlers::delete_term),
		)
		.route(
			"/admin/rooms",
			get(base_handlers::list_rooms).post(base_handlers::create_room),
		)
		.route(
			"/admin/rooms/{rid}",
			patch(base_handlers::update_room).delete(base_handlers::delete_room),
		)
		.route(
			"/admin/offerings",
			get(base_handlers::list_offerings).post(base_handlers::create_offering),
		)
		.route(
			"/admin/offerings/{oid}",
			patch(base_handlers::update_offering).delete(base_handlers::delete_offering),
		)
		.route(
			"/admin/offerings/{oid}/slots",
			get(base_handlers::list_slots).post(base_handlers::create_slot),
		)
		.route(
			"/admin/offerings/{oid}/slots/{lesson_day}/{period_no}",
			axum::routing::delete(base_handlers::delete_slot),
		)
		.route(
			"/admin/prereqs",
			get(base_handlers::list_prereqs).post(base_handlers::create_prereq),
		)
		.route(
			"/admin/prereqs/{code}/{required_code}",
			axum::routing::delete(base_handlers::delete_prereq),
		)
		.route("/admin/grade-changes", get(report_handlers::grade_changes))
		.route("/admin/reports/choices", get(report_handlers::choices))
		.route(
			"/admin/reports/saturation",
			get(report_handlers::saturation),
		)
		.route(
			"/admin/reports/teacher-workload",
			get(report_handlers::workload),
		)
		.route(
			"/admin/reports/room-usage",
			get(report_handlers::room_usage),
		)
		.route("/admin/reports/ratings", get(report_handlers::ratings))
		.route_layer(from_fn_with_state(Role::Adm, require_role));
	let student = Router::new()
		.route(
			"/student/offerings/available",
			get(student_handlers::list_available),
		)
		.route(
			"/student/enrollments",
			get(student_handlers::list_enrollments).post(student_handlers::enroll),
		)
		.route("/student/overview", get(student_handlers::get_overview))
		.route(
			"/student/enrollments/{oid}",
			delete(student_handlers::drop_course),
		)
		.route("/student/schedule", get(student_handlers::list_schedule))
		.route("/student/evaluations", post(student_handlers::evaluate))
		.route("/student/contact", patch(student_handlers::update_contact))
		.route_layer(from_fn_with_state(Role::Stu, require_role));
	let teacher = Router::new()
		.route("/teacher/offerings", get(teacher_handlers::list_offerings))
		.route(
			"/teacher/offerings/{oid}/roster",
			get(teacher_handlers::list_roster),
		)
		.route(
			"/teacher/offerings/{oid}/grades/{sid}",
			patch(teacher_handlers::update_grade),
		)
		.route(
			"/teacher/offerings/{oid}/stats",
			get(teacher_handlers::get_stats),
		)
		.route(
			"/teacher/offerings/{oid}/ratings",
			get(teacher_handlers::get_ratings),
		)
		.route_layer(from_fn_with_state(Role::Tea, require_role));
	let counselor = Router::new()
		.route(
			"/counselor/current-term",
			get(counselor_handlers::get_current_term),
		)
		.route("/counselor/classes", get(counselor_handlers::list_classes))
		.route(
			"/counselor/classes/{cid}/students",
			get(counselor_handlers::list_students),
		)
		.route(
			"/counselor/classes/{cid}/stats",
			get(counselor_handlers::class_stats),
		)
		.route(
			"/counselor/classes/{cid}/term-stats",
			get(counselor_handlers::term_stats),
		)
		.route(
			"/counselor/classes/{cid}/warnings",
			get(counselor_handlers::warnings),
		)
		.route(
			"/counselor/classes/{cid}/focus",
			get(counselor_handlers::focus),
		)
		.route(
			"/counselor/classes/{cid}/top-courses",
			get(counselor_handlers::top_courses),
		)
		.route(
			"/counselor/classes/{cid}/ranking",
			get(counselor_handlers::ranking),
		)
		.route(
			"/counselor/classes/{cid}/scholars",
			get(counselor_handlers::scholars),
		)
		.route(
			"/counselor/students/{sid}/grades",
			get(counselor_handlers::student_grades),
		)
		.route_layer(from_fn_with_state(Role::Adv, require_role));
	let api = Router::new()
		.merge(admin)
		.merge(student)
		.merge(teacher)
		.merge(counselor)
		.route("/users/me", get(auth::me))
		.route("/auth/change-password", post(auth::change_password))
		.route_layer(from_fn_with_state(state.clone(), authenticate))
		.route("/auth/register", post(auth::register))
		.route("/auth/login", post(auth::login))
		.layer(DefaultBodyLimit::max(8192));
	Router::new()
		.nest(API_PREFIX, api)
		.route(&health_path, get(handlers::health::health_check))
		.route(&ready_path, get(handlers::health::readiness_check))
		.layer(from_fn(log_requests))
		.with_state(state)
}
