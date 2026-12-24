<script lang="ts">
	import { onMount } from 'svelte';
	import type { Profile } from '../../../lib/api/auth';
	import {
		createCohort,
		createCourse,
		createMajor,
		createRoom,
		deleteCohort,
		deleteCourse,
		deleteMajor,
		deleteRoom,
		deleteTerm,
		listCohorts,
		listCourses,
		listMajors,
		listPeople,
		listRooms,
		listTerms,
		updateCohort,
		updateCourse,
		updateMajor,
		updateRoom,
		updateTerm,
		type Cohort,
		type Course,
		type Major,
		type Person,
		type Room,
		type Term
	} from '../../../lib/api/admin';
	import { errorMessage as describeError } from '../../../lib/api/client';
	import { STATE_LABELS } from '../../../lib/auth/roles';
	import { loadStaffSession, redirectOnAuthFailure } from '../../../lib/staff/session';
	import StaffShell from '../../../lib/components/StaffShell.svelte';

	const tabs = [
		{ key: 'majors', label: '专业' },
		{ key: 'cohorts', label: '行政班' },
		{ key: 'terms', label: '学期' },
		{ key: 'rooms', label: '教室' },
		{ key: 'courses', label: '课程' }
	] as const;

	type Section = (typeof tabs)[number]['key'];

	const fieldClass =
		'h-11 w-full rounded-xl border border-line bg-midnight px-3.5 text-sm text-foreground transition-colors placeholder:text-muted/50 focus:border-accent/70 focus:ring-2 focus:ring-accent/20 focus:outline-none disabled:cursor-not-allowed disabled:opacity-70';
	const labelClass = 'mb-1.5 block text-xs font-medium text-muted';
	const primaryButtonClass =
		'inline-flex h-11 w-full items-center justify-center gap-2 rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-70';
	const secondaryButtonClass =
		'inline-flex h-10 items-center justify-center rounded-xl border border-line px-4 text-sm font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60';
	const rowActionClass =
		'inline-flex h-8 items-center justify-center rounded-lg border border-line px-2.5 text-xs font-medium text-muted transition-colors hover:border-accent/40 hover:text-foreground focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60';
	const rowDeleteClass =
		'inline-flex h-8 items-center justify-center rounded-lg border border-line px-2.5 text-xs font-medium text-muted transition-colors hover:border-danger/40 hover:text-danger focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60';

	let user = $state<Profile | null>(null);
	let token = '';
	let booting = $state(true);
	let bootError = $state('');
	let section = $state<Section>('majors');
	let notice = $state('');
	let error = $state('');

	let majors = $state<Major[]>([]);
	let cohorts = $state<Cohort[]>([]);
	let terms = $state<Term[]>([]);
	let rooms = $state<Room[]>([]);
	let courses = $state<Course[]>([]);
	let advisors = $state<Person[]>([]);

	// 专业表单
	let majorEditing = $state<string | null>(null);
	let majorMid = $state('');
	let majorMname = $state('');
	let majorSaving = $state(false);
	let majorDeleting = $state('');

	// 行政班表单
	let cohortEditing = $state<string | null>(null);
	let cohortCid = $state('');
	let cohortCname = $state('');
	let cohortMid = $state('');
	let cohortAdvisor = $state('');
	let cohortSaving = $state(false);
	let cohortDeleting = $state('');

	// 学期表单
	let termEditing = $state<string | null>(null);
	let termTid = $state('');
	let termStarts = $state('');
	let termEnds = $state('');
	let termOpens = $state('');
	let termCloses = $state('');
	let termSaving = $state(false);
	let termDeleting = $state('');

	// 教室表单
	let roomEditing = $state<string | null>(null);
	let roomRid = $state('');
	let roomSeats = $state<number | null>(null);
	let roomSaving = $state(false);
	let roomDeleting = $state('');

	// 课程表单
	let courseEditing = $state<string | null>(null);
	let courseCode = $state('');
	let courseTitle = $state('');
	let courseCredits = $state<number | null>(null);
	let courseSaving = $state(false);
	let courseDeleting = $state('');

	function majorName(mid: string): string {
		return majors.find((item) => item.mid === mid)?.mname ?? '—';
	}

	function advisorName(uid: string): string {
		const person = advisors.find((item) => item.uid === uid);
		if (!person) return '—';
		return `${person.full_name}（${STATE_LABELS[person.state]}）`;
	}

	onMount(() => {
		void boot();
	});

	async function boot() {
		bootError = '';
		booting = true;

		try {
			const session = await loadStaffSession('ADM');
			if (!session) return;
			user = session.user;
			token = session.token;
			const [majorData, cohortData, termData, roomData, courseData, peopleData] = await Promise.all(
				[
					listMajors(token),
					listCohorts(token),
					listTerms(token),
					listRooms(token),
					listCourses(token),
					listPeople(token, { kind: 'ADV', page_size: 100 })
				]
			);
			majors = majorData;
			cohorts = cohortData;
			terms = termData;
			rooms = roomData;
			courses = courseData;
			advisors = peopleData.items;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			bootError = describeError(cause, '无法加载基础数据，请稍后重试。');
		} finally {
			booting = false;
		}
	}

	function selectSection(next: Section) {
		if (next === section) return;
		notice = '';
		error = '';
		section = next;
	}

	async function reloadMajors() {
		try {
			majors = await listMajors(token);
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '刷新专业列表失败，请稍后重试。');
		}
	}

	async function reloadCohorts() {
		try {
			cohorts = await listCohorts(token);
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '刷新行政班列表失败，请稍后重试。');
		}
	}

	async function reloadTerms() {
		try {
			terms = await listTerms(token);
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '刷新学期列表失败，请稍后重试。');
		}
	}

	async function reloadRooms() {
		try {
			rooms = await listRooms(token);
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '刷新教室列表失败，请稍后重试。');
		}
	}

	async function reloadCourses() {
		try {
			courses = await listCourses(token);
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '刷新课程列表失败，请稍后重试。');
		}
	}

	// ---------- 专业 ----------
	function resetMajorForm() {
		majorEditing = null;
		majorMid = '';
		majorMname = '';
	}

	function editMajor(major: Major) {
		notice = '';
		error = '';
		majorEditing = major.mid;
		majorMid = major.mid;
		majorMname = major.mname;
	}

	async function submitMajor(event: SubmitEvent) {
		event.preventDefault();
		if (majorSaving || majorDeleting) return;
		notice = '';
		error = '';

		const mid = majorMid.trim();
		const mname = majorMname.trim();
		if (!mid) {
			error = '请输入专业编号。';
			return;
		}
		if ([...mid].length > 12) {
			error = '专业编号不能超过 12 个字符。';
			return;
		}
		if (!mname) {
			error = '请输入专业名称。';
			return;
		}
		if ([...mname].length > 60) {
			error = '专业名称不能超过 60 个字符。';
			return;
		}

		majorSaving = true;
		try {
			if (majorEditing) {
				const updated = await updateMajor(token, majorEditing, mname);
				notice = `已更新专业 ${updated.mid}。`;
			} else {
				const created = await createMajor(token, { mid, mname });
				notice = `已新增专业 ${created.mid}。`;
			}
			resetMajorForm();
			await reloadMajors();
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '保存专业失败，请稍后重试。');
		} finally {
			majorSaving = false;
		}
	}

	async function removeMajor(major: Major) {
		if (majorSaving || majorDeleting) return;
		notice = '';
		error = '';
		if (
			!window.confirm(
				`确定删除专业 ${major.mid}（${major.mname}）吗？专业下仍有行政班时将无法删除。`
			)
		) {
			return;
		}

		majorDeleting = major.mid;
		try {
			await deleteMajor(token, major.mid);
			if (majorEditing === major.mid) resetMajorForm();
			await reloadMajors();
			notice = `已删除专业 ${major.mid}。`;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '删除专业失败，请稍后重试。');
		} finally {
			majorDeleting = '';
		}
	}

	// ---------- 行政班 ----------
	function resetCohortForm() {
		cohortEditing = null;
		cohortCid = '';
		cohortCname = '';
		cohortMid = '';
		cohortAdvisor = '';
	}

	function editCohort(cohort: Cohort) {
		notice = '';
		error = '';
		cohortEditing = cohort.cid;
		cohortCid = cohort.cid;
		cohortCname = cohort.cname;
		cohortMid = cohort.mid;
		cohortAdvisor = cohort.advisor;
	}

	async function submitCohort(event: SubmitEvent) {
		event.preventDefault();
		if (cohortSaving || cohortDeleting) return;
		notice = '';
		error = '';

		const cid = cohortCid.trim();
		const cname = cohortCname.trim();
		if (!cid) {
			error = '请输入行政班编号。';
			return;
		}
		if ([...cid].length > 12) {
			error = '行政班编号不能超过 12 个字符。';
			return;
		}
		if (!cname) {
			error = '请输入行政班名称。';
			return;
		}
		if ([...cname].length > 40) {
			error = '行政班名称不能超过 40 个字符。';
			return;
		}
		if (!cohortMid) {
			error = '请选择所属专业。';
			return;
		}
		if (!cohortAdvisor) {
			error = '请选择辅导员。';
			return;
		}

		cohortSaving = true;
		try {
			if (cohortEditing) {
				const updated = await updateCohort(token, cohortEditing, {
					cname,
					mid: cohortMid,
					advisor: cohortAdvisor
				});
				notice = `已更新行政班 ${updated.cid}。`;
			} else {
				const created = await createCohort(token, {
					cid,
					cname,
					mid: cohortMid,
					advisor: cohortAdvisor
				});
				notice = `已新增行政班 ${created.cid}。`;
			}
			resetCohortForm();
			await reloadCohorts();
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '保存行政班失败，请稍后重试。');
		} finally {
			cohortSaving = false;
		}
	}

	async function removeCohort(cohort: Cohort) {
		if (cohortSaving || cohortDeleting) return;
		notice = '';
		error = '';
		if (
			!window.confirm(
				`确定删除行政班 ${cohort.cid}（${cohort.cname}）吗？班内仍有学生时将无法删除。`
			)
		) {
			return;
		}

		cohortDeleting = cohort.cid;
		try {
			await deleteCohort(token, cohort.cid);
			if (cohortEditing === cohort.cid) resetCohortForm();
			await reloadCohorts();
			notice = `已删除行政班 ${cohort.cid}。`;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '删除行政班失败，请稍后重试。');
		} finally {
			cohortDeleting = '';
		}
	}

	// ---------- 学期 ----------
	function resetTermForm() {
		termEditing = null;
		termTid = '';
		termStarts = '';
		termEnds = '';
		termOpens = '';
		termCloses = '';
	}

	function editTerm(term: Term) {
		notice = '';
		error = '';
		termEditing = term.tid;
		termTid = term.tid;
		termStarts = term.starts;
		termEnds = term.ends;
		termOpens = term.opens;
		termCloses = term.closes;
	}

	async function submitTerm(event: SubmitEvent) {
		event.preventDefault();
		if (termSaving || termDeleting || !termEditing) return;
		notice = '';
		error = '';

		const tid = termTid.trim();
		const starts = termStarts.trim();
		const ends = termEnds.trim();
		const opens = termOpens.trim();
		const closes = termCloses.trim();

		if (!tid) {
			error = '请输入学期编号。';
			return;
		}
		if ([...tid].length > 12) {
			error = '学期编号不能超过 12 个字符。';
			return;
		}
		if (!starts || !ends) {
			error = '请选择学期的开始日期和结束日期。';
			return;
		}
		if (!opens || !closes) {
			error = '请选择选课开始时间和结束时间。';
			return;
		}
		const years = [starts, ends, opens, closes].map((value) => Number(value.slice(0, 4)));
		if (years.some((year) => !Number.isInteger(year) || year < 2000 || year > 2100)) {
			error = '学期日期年份需在 2000–2100 之间。';
			return;
		}
		if (starts > ends) {
			error = '学期开始日期不能晚于结束日期。';
			return;
		}
		if (opens >= closes) {
			error = '选课开始时间必须早于结束时间。';
			return;
		}
		if (closes.slice(0, 10) > ends) {
			error = '选课结束时间不能晚于学期结束日期。';
			return;
		}

		termSaving = true;
		try {
			const updated = await updateTerm(token, termEditing, { starts, ends, opens, closes });
			notice = `已更新学期 ${updated.tid}。`;
			resetTermForm();
			await reloadTerms();
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '保存学期失败，请稍后重试。');
		} finally {
			termSaving = false;
		}
	}

	async function removeTerm(term: Term) {
		if (termSaving || termDeleting) return;
		notice = '';
		error = '';
		if (!window.confirm(`确定删除学期 ${term.tid} 吗？学期下仍有教学班时将无法删除。`)) {
			return;
		}

		termDeleting = term.tid;
		try {
			await deleteTerm(token, term.tid);
			if (termEditing === term.tid) resetTermForm();
			await reloadTerms();
			notice = `已删除学期 ${term.tid}。`;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '删除学期失败，请稍后重试。');
		} finally {
			termDeleting = '';
		}
	}

	// ---------- 教室 ----------
	function resetRoomForm() {
		roomEditing = null;
		roomRid = '';
		roomSeats = null;
	}

	function editRoom(room: Room) {
		notice = '';
		error = '';
		roomEditing = room.rid;
		roomRid = room.rid;
		roomSeats = room.seats;
	}

	async function submitRoom(event: SubmitEvent) {
		event.preventDefault();
		if (roomSaving || roomDeleting) return;
		notice = '';
		error = '';

		const rid = roomRid.trim();
		const seats = roomSeats;

		if (!rid) {
			error = '请输入教室编号。';
			return;
		}
		if ([...rid].length > 20) {
			error = '教室编号不能超过 20 个字符。';
			return;
		}
		if (seats === null || !Number.isInteger(seats) || seats <= 0 || seats > 2147483647) {
			error = '座位数必须为正整数。';
			return;
		}

		roomSaving = true;
		try {
			if (roomEditing) {
				const updated = await updateRoom(token, roomEditing, seats);
				notice = `已更新教室 ${updated.rid}，座位数 ${updated.seats}。`;
			} else {
				const created = await createRoom(token, { rid, seats });
				notice = `已新增教室 ${created.rid}，座位数 ${created.seats}。`;
			}
			resetRoomForm();
			await reloadRooms();
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '保存教室失败，请稍后重试。');
		} finally {
			roomSaving = false;
		}
	}

	async function removeRoom(room: Room) {
		if (roomSaving || roomDeleting) return;
		notice = '';
		error = '';
		if (!window.confirm(`确定删除教室 ${room.rid} 吗？教室仍被排课节次引用时将无法删除。`)) {
			return;
		}

		roomDeleting = room.rid;
		try {
			await deleteRoom(token, room.rid);
			if (roomEditing === room.rid) resetRoomForm();
			await reloadRooms();
			notice = `已删除教室 ${room.rid}。`;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '删除教室失败，请稍后重试。');
		} finally {
			roomDeleting = '';
		}
	}

	// ---------- 课程 ----------
	function resetCourseForm() {
		courseEditing = null;
		courseCode = '';
		courseTitle = '';
		courseCredits = null;
	}

	function editCourse(course: Course) {
		notice = '';
		error = '';
		courseEditing = course.code;
		courseCode = course.code;
		courseTitle = course.title;
		courseCredits = course.credits;
	}

	async function submitCourse(event: SubmitEvent) {
		event.preventDefault();
		if (courseSaving || courseDeleting) return;
		notice = '';
		error = '';

		const code = courseCode.trim();
		const title = courseTitle.trim();
		const credits = courseCredits;

		if (!code) {
			error = '请输入课程号。';
			return;
		}
		if ([...code].length > 16) {
			error = '课程号不能超过 16 个字符。';
			return;
		}
		if (!title) {
			error = '请输入课程名称。';
			return;
		}
		if ([...title].length > 80) {
			error = '课程名称不能超过 80 个字符。';
			return;
		}
		if (
			credits === null ||
			!Number.isFinite(credits) ||
			credits <= 0 ||
			credits > 999.9 ||
			Math.abs(credits * 10 - Math.round(credits * 10)) > 1e-9
		) {
			error = '学分必须大于 0、不超过 999.9，且最多保留一位小数。';
			return;
		}

		courseSaving = true;
		try {
			if (courseEditing) {
				const updated = await updateCourse(token, courseEditing, { title, credits });
				notice = `已更新课程 ${updated.code}。`;
			} else {
				const created = await createCourse(token, { code, title, credits });
				notice = `已新增课程 ${created.code}。`;
			}
			resetCourseForm();
			await reloadCourses();
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '保存课程失败，请稍后重试。');
		} finally {
			courseSaving = false;
		}
	}

	async function removeCourse(course: Course) {
		if (courseSaving || courseDeleting) return;
		notice = '';
		error = '';
		if (
			!window.confirm(
				`确定删除课程 ${course.code}（${course.title}）吗？课程仍被教学班或先修关系引用时将无法删除。`
			)
		) {
			return;
		}

		courseDeleting = course.code;
		try {
			await deleteCourse(token, course.code);
			if (courseEditing === course.code) resetCourseForm();
			await reloadCourses();
			notice = `已删除课程 ${course.code}。`;
		} catch (cause) {
			if (await redirectOnAuthFailure(cause)) return;
			error = describeError(cause, '删除课程失败，请稍后重试。');
		} finally {
			courseDeleting = '';
		}
	}
</script>

<svelte:head>
	<title>基础数据 · SCS Student Course System</title>
	<meta name="description" content="管理员维护专业、行政班、学期、教室和课程等基础数据。" />
</svelte:head>

{#if booting}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="flex items-center gap-3 text-sm">
			<span
				class="h-4 w-4 rounded-full border-2 border-line border-t-accent motion-safe:animate-spin"
				aria-hidden="true"
			></span>
			正在加载基础数据…
		</p>
	</main>
{:else if bootError}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6">
		<div class="w-full max-w-md rounded-3xl border border-line bg-surface p-7">
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">Admin data</p>
			<h1 class="mt-2 text-xl font-semibold text-foreground">无法加载基础数据</h1>
			<p role="alert" class="mt-3 text-sm leading-6 text-danger">{bootError}</p>
			<button
				type="button"
				onclick={() => void boot()}
				class="mt-6 inline-flex h-10 items-center justify-center rounded-xl bg-primary px-4 text-sm font-semibold text-foreground transition hover:brightness-110 focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none"
			>
				重试
			</button>
		</div>
	</main>
{:else if user}
	<StaffShell {user} active="academics">
		<header>
			<p class="text-[11px] font-semibold tracking-[0.28em] text-accent uppercase">Admin data</p>
			<h1 class="mt-2 text-3xl font-semibold tracking-tight text-foreground sm:text-4xl">
				基础数据
			</h1>
		</header>

		<div class="mt-6 flex flex-wrap gap-2" role="tablist" aria-label="基础数据分类">
			{#each tabs as tab (tab.key)}
				<button
					type="button"
					role="tab"
					id={`tab-${tab.key}`}
					aria-selected={section === tab.key}
					aria-controls={`panel-${tab.key}`}
					onclick={() => selectSection(tab.key)}
					class="rounded-xl border px-3.5 py-2 text-xs font-medium transition-colors focus-visible:ring-2 focus-visible:ring-accent/50 focus-visible:outline-none {section ===
					tab.key
						? 'border-accent/40 bg-accent/15 text-accent'
						: 'border-line/70 bg-surface text-muted hover:text-foreground'}"
				>
					{tab.label}
				</button>
			{/each}
		</div>

		{#if notice}
			<div
				role="status"
				class="mt-5 rounded-2xl border border-success/30 bg-success/10 px-4 py-3 text-sm text-success"
			>
				{notice}
			</div>
		{/if}
		{#if error}
			<div
				role="alert"
				class="mt-5 rounded-2xl border border-danger/30 bg-danger/10 px-4 py-3 text-sm text-danger"
			>
				{error}
			</div>
		{/if}

		{#if section === 'majors'}
			<div
				id="panel-majors"
				role="tabpanel"
				aria-labelledby="tab-majors"
				class="mt-5 grid items-start gap-6 xl:grid-cols-[minmax(320px,380px)_minmax(0,1fr)]"
			>
				<section
					aria-labelledby="major-form-heading"
					class="rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<h2 id="major-form-heading" class="text-base font-semibold text-foreground">
						{majorEditing ? '编辑专业' : '新增专业'}
					</h2>
					<p class="mt-1 text-xs leading-5 text-muted">
						专业编号创建后不可修改，名称最长 60 字符。
					</p>
					<form
						class="mt-5 space-y-4"
						aria-label="专业表单"
						aria-busy={majorSaving}
						novalidate
						onsubmit={submitMajor}
					>
						<div>
							<label for="major-mid" class={labelClass}>专业编号</label>
							<input
								id="major-mid"
								name="mid"
								type="text"
								bind:value={majorMid}
								disabled={majorEditing !== null || majorSaving}
								autocomplete="off"
								spellcheck="false"
								placeholder="例如 SE"
								class={fieldClass}
							/>
						</div>
						<div>
							<label for="major-mname" class={labelClass}>专业名称</label>
							<input
								id="major-mname"
								name="mname"
								type="text"
								bind:value={majorMname}
								disabled={majorSaving}
								autocomplete="off"
								placeholder="例如 软件工程"
								class={fieldClass}
							/>
						</div>
						<div class="flex flex-wrap items-center gap-2">
							<button type="submit" disabled={majorSaving} class="{primaryButtonClass} flex-1">
								{#if majorSaving}
									<span
										class="h-4 w-4 rounded-full border-2 border-foreground/30 border-t-foreground motion-safe:animate-spin"
										aria-hidden="true"
									></span>
									正在保存…
								{:else}
									{majorEditing ? '保存修改' : '新增专业'}
								{/if}
							</button>
							{#if majorEditing}
								<button
									type="button"
									onclick={resetMajorForm}
									disabled={majorSaving}
									class={secondaryButtonClass}
								>
									取消编辑
								</button>
							{/if}
						</div>
					</form>
				</section>

				<section
					aria-labelledby="major-list-heading"
					class="min-w-0 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<div class="flex flex-wrap items-center justify-between gap-3">
						<h2 id="major-list-heading" class="text-base font-semibold text-foreground">
							专业列表
						</h2>
						<p class="text-xs text-muted">共 {majors.length} 个专业</p>
					</div>
					{#if majors.length === 0}
						<p
							class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
						>
							暂无专业数据。
						</p>
					{:else}
						<div class="mt-4 overflow-x-auto">
							<table class="w-full min-w-[520px] text-left text-sm">
								<caption class="sr-only">专业列表，包含编辑和删除操作</caption>
								<thead class="text-[11px] tracking-wide text-muted uppercase">
									<tr>
										<th scope="col" class="pr-4 pb-2 font-medium">专业编号</th>
										<th scope="col" class="pr-4 pb-2 font-medium">专业名称</th>
										<th scope="col" class="pb-2 font-medium">操作</th>
									</tr>
								</thead>
								<tbody>
									{#each majors as major (major.mid)}
										<tr class="border-t border-line/60">
											<td class="py-3 pr-4 font-mono text-xs text-foreground">{major.mid}</td>
											<td class="py-3 pr-4 text-foreground">{major.mname}</td>
											<td class="py-3">
												<div class="flex flex-wrap items-center gap-2">
													<button
														type="button"
														onclick={() => editMajor(major)}
														disabled={majorSaving || majorDeleting !== ''}
														class={rowActionClass}
													>
														编辑
													</button>
													<button
														type="button"
														onclick={() => void removeMajor(major)}
														disabled={majorSaving || majorDeleting !== ''}
														class={rowDeleteClass}
													>
														{majorDeleting === major.mid ? '删除中…' : '删除'}
													</button>
												</div>
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				</section>
			</div>
		{:else if section === 'cohorts'}
			<div
				id="panel-cohorts"
				role="tabpanel"
				aria-labelledby="tab-cohorts"
				class="mt-5 grid items-start gap-6 xl:grid-cols-[minmax(320px,380px)_minmax(0,1fr)]"
			>
				<section
					aria-labelledby="cohort-form-heading"
					class="rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<h2 id="cohort-form-heading" class="text-base font-semibold text-foreground">
						{cohortEditing ? '编辑行政班' : '新增行政班'}
					</h2>
					<p class="mt-1 text-xs leading-5 text-muted">
						行政班编号创建后不可修改；辅导员仅列出 ADV 账号。
					</p>
					<form
						class="mt-5 space-y-4"
						aria-label="行政班表单"
						aria-busy={cohortSaving}
						novalidate
						onsubmit={submitCohort}
					>
						<div>
							<label for="cohort-cid" class={labelClass}>行政班编号</label>
							<input
								id="cohort-cid"
								name="cid"
								type="text"
								bind:value={cohortCid}
								disabled={cohortEditing !== null || cohortSaving}
								autocomplete="off"
								spellcheck="false"
								placeholder="例如 C3"
								class={fieldClass}
							/>
						</div>
						<div>
							<label for="cohort-cname" class={labelClass}>行政班名称</label>
							<input
								id="cohort-cname"
								name="cname"
								type="text"
								bind:value={cohortCname}
								disabled={cohortSaving}
								autocomplete="off"
								placeholder="例如 计算机三班"
								class={fieldClass}
							/>
						</div>
						<div>
							<label for="cohort-mid" class={labelClass}>所属专业</label>
							<select
								id="cohort-mid"
								name="mid"
								bind:value={cohortMid}
								disabled={cohortSaving}
								class={fieldClass}
							>
								<option value="">请选择专业</option>
								{#each majors as major (major.mid)}
									<option value={major.mid}>{major.mid} · {major.mname}</option>
								{/each}
							</select>
							{#if majors.length === 0}
								<p class="mt-1.5 text-[11px] leading-5 text-muted">
									当前没有专业，请先在“专业”标签页新增。
								</p>
							{/if}
						</div>
						<div>
							<label for="cohort-advisor" class={labelClass}>辅导员</label>
							<select
								id="cohort-advisor"
								name="advisor"
								bind:value={cohortAdvisor}
								disabled={cohortSaving}
								class={fieldClass}
							>
								<option value="">请选择辅导员</option>
								{#each advisors as advisor (advisor.uid)}
									<option value={advisor.uid}>
										{advisor.uid} · {advisor.full_name}{advisor.state === 'ACTIVE'
											? ''
											: `（${STATE_LABELS[advisor.state]}）`}
									</option>
								{/each}
							</select>
							<p class="mt-1.5 text-[11px] leading-5 text-muted">
								辅导员须为正常状态的 ADV 账号；其他状态会被后端拒绝。
							</p>
						</div>
						<div class="flex flex-wrap items-center gap-2">
							<button type="submit" disabled={cohortSaving} class="{primaryButtonClass} flex-1">
								{#if cohortSaving}
									<span
										class="h-4 w-4 rounded-full border-2 border-foreground/30 border-t-foreground motion-safe:animate-spin"
										aria-hidden="true"
									></span>
									正在保存…
								{:else}
									{cohortEditing ? '保存修改' : '新增行政班'}
								{/if}
							</button>
							{#if cohortEditing}
								<button
									type="button"
									onclick={resetCohortForm}
									disabled={cohortSaving}
									class={secondaryButtonClass}
								>
									取消编辑
								</button>
							{/if}
						</div>
					</form>
				</section>

				<section
					aria-labelledby="cohort-list-heading"
					class="min-w-0 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<div class="flex flex-wrap items-center justify-between gap-3">
						<h2 id="cohort-list-heading" class="text-base font-semibold text-foreground">
							行政班列表
						</h2>
						<p class="text-xs text-muted">共 {cohorts.length} 个行政班</p>
					</div>
					{#if cohorts.length === 0}
						<p
							class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
						>
							暂无行政班数据。
						</p>
					{:else}
						<div class="mt-4 overflow-x-auto">
							<table class="w-full min-w-[660px] text-left text-sm">
								<caption class="sr-only">行政班列表，包含编辑和删除操作</caption>
								<thead class="text-[11px] tracking-wide text-muted uppercase">
									<tr>
										<th scope="col" class="pr-4 pb-2 font-medium">编号</th>
										<th scope="col" class="pr-4 pb-2 font-medium">名称</th>
										<th scope="col" class="pr-4 pb-2 font-medium">专业</th>
										<th scope="col" class="pr-4 pb-2 font-medium">辅导员</th>
										<th scope="col" class="pb-2 font-medium">操作</th>
									</tr>
								</thead>
								<tbody>
									{#each cohorts as cohort (cohort.cid)}
										<tr class="border-t border-line/60">
											<td class="py-3 pr-4 font-mono text-xs text-foreground">{cohort.cid}</td>
											<td class="py-3 pr-4 text-foreground">{cohort.cname}</td>
											<td class="py-3 pr-4 text-muted">
												<span class="font-mono text-xs text-foreground">{cohort.mid}</span>
												<span class="block text-[11px]">{majorName(cohort.mid)}</span>
											</td>
											<td class="py-3 pr-4 text-muted">
												<span class="font-mono text-xs text-foreground">{cohort.advisor}</span>
												<span class="block text-[11px]">{advisorName(cohort.advisor)}</span>
											</td>
											<td class="py-3">
												<div class="flex flex-wrap items-center gap-2">
													<button
														type="button"
														onclick={() => editCohort(cohort)}
														disabled={cohortSaving || cohortDeleting !== ''}
														class={rowActionClass}
													>
														编辑
													</button>
													<button
														type="button"
														onclick={() => void removeCohort(cohort)}
														disabled={cohortSaving || cohortDeleting !== ''}
														class={rowDeleteClass}
													>
														{cohortDeleting === cohort.cid ? '删除中…' : '删除'}
													</button>
												</div>
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				</section>
			</div>
		{:else if section === 'terms'}
			<div
				id="panel-terms"
				role="tabpanel"
				aria-labelledby="tab-terms"
				class="mt-5 grid items-start gap-6 {termEditing
					? 'xl:grid-cols-[minmax(320px,380px)_minmax(0,1fr)]'
					: ''}"
			>
				{#if termEditing}
					<section
						aria-labelledby="term-form-heading"
						class="rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
					>
						<h2 id="term-form-heading" class="text-base font-semibold text-foreground">编辑学期</h2>
						<p class="mt-1 text-xs leading-5 text-muted">
							学期编号创建后不可修改；开始日期不能晚于结束日期，选课开始时间必须早于结束时间。
						</p>
						<form
							class="mt-5 space-y-4"
							aria-label="学期表单"
							aria-busy={termSaving}
							novalidate
							onsubmit={submitTerm}
						>
							<div>
								<label for="term-tid" class={labelClass}>学期编号</label>
								<input
									id="term-tid"
									name="tid"
									type="text"
									bind:value={termTid}
									disabled={termEditing !== null || termSaving}
									autocomplete="off"
									spellcheck="false"
									placeholder="例如 S3"
									class={fieldClass}
								/>
							</div>
							<div class="grid gap-4 sm:grid-cols-2">
								<div>
									<label for="term-starts" class={labelClass}>开始日期</label>
									<input
										id="term-starts"
										name="starts"
										type="date"
										min="2000-01-01"
										max="2100-12-31"
										bind:value={termStarts}
										disabled={termSaving}
										class={fieldClass}
									/>
								</div>
								<div>
									<label for="term-ends" class={labelClass}>结束日期</label>
									<input
										id="term-ends"
										name="ends"
										type="date"
										min="2000-01-01"
										max="2100-12-31"
										bind:value={termEnds}
										disabled={termSaving}
										class={fieldClass}
									/>
								</div>
							</div>
							<div class="grid gap-4 sm:grid-cols-2">
								<div>
									<label for="term-opens" class={labelClass}>选课开始时间</label>
									<input
										id="term-opens"
										name="opens"
										type="datetime-local"
										step="1"
										min="2000-01-01T00:00"
										max="2100-12-31T23:59"
										bind:value={termOpens}
										disabled={termSaving}
										class={fieldClass}
									/>
								</div>
								<div>
									<label for="term-closes" class={labelClass}>选课结束时间</label>
									<input
										id="term-closes"
										name="closes"
										type="datetime-local"
										step="1"
										min="2000-01-01T00:00"
										max="2100-12-31T23:59"
										bind:value={termCloses}
										disabled={termSaving}
										class={fieldClass}
									/>
								</div>
							</div>
							<div class="flex flex-wrap items-center gap-2">
								<button type="submit" disabled={termSaving} class="{primaryButtonClass} flex-1">
									{#if termSaving}
										<span
											class="h-4 w-4 rounded-full border-2 border-foreground/30 border-t-foreground motion-safe:animate-spin"
											aria-hidden="true"
										></span>
										正在保存…
									{:else}
										保存修改
									{/if}
								</button>
								<button
									type="button"
									onclick={resetTermForm}
									disabled={termSaving}
									class={secondaryButtonClass}
								>
									取消编辑
								</button>
							</div>
						</form>
					</section>
				{/if}

				<section
					aria-labelledby="term-list-heading"
					class="min-w-0 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<div class="flex flex-wrap items-center justify-between gap-3">
						<h2 id="term-list-heading" class="text-base font-semibold text-foreground">学期列表</h2>
						<p class="text-xs text-muted">共 {terms.length} 个学期</p>
					</div>
					{#if terms.length === 0}
						<p
							class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
						>
							暂无学期数据。
						</p>
					{:else}
						<div class="mt-4 overflow-x-auto">
							<table class="w-full min-w-[680px] text-left text-sm">
								<caption class="sr-only">学期列表，包含编辑和删除操作</caption>
								<thead class="text-[11px] tracking-wide text-muted uppercase">
									<tr>
										<th scope="col" class="pr-4 pb-2 font-medium">学期</th>
										<th scope="col" class="pr-4 pb-2 font-medium">起止日期</th>
										<th scope="col" class="pr-4 pb-2 font-medium">选课窗口</th>
										<th scope="col" class="pb-2 font-medium">操作</th>
									</tr>
								</thead>
								<tbody>
									{#each terms as term (term.tid)}
										<tr class="border-t border-line/60">
											<td class="py-3 pr-4 font-mono text-xs text-foreground">{term.tid}</td>
											<td class="py-3 pr-4 text-xs text-foreground">
												{term.starts} 至 {term.ends}
											</td>
											<td class="py-3 pr-4 text-xs text-muted">
												{term.opens.replace('T', ' ')} 至 {term.closes.replace('T', ' ')}
											</td>
											<td class="py-3">
												<div class="flex flex-wrap items-center gap-2">
													<button
														type="button"
														onclick={() => editTerm(term)}
														disabled={termSaving || termDeleting !== ''}
														class={rowActionClass}
													>
														编辑
													</button>
													<button
														type="button"
														onclick={() => void removeTerm(term)}
														disabled={termSaving || termDeleting !== ''}
														class={rowDeleteClass}
													>
														{termDeleting === term.tid ? '删除中…' : '删除'}
													</button>
												</div>
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				</section>
			</div>
		{:else if section === 'rooms'}
			<div
				id="panel-rooms"
				role="tabpanel"
				aria-labelledby="tab-rooms"
				class="mt-5 grid items-start gap-6 xl:grid-cols-[minmax(320px,380px)_minmax(0,1fr)]"
			>
				<section
					aria-labelledby="room-form-heading"
					class="rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<h2 id="room-form-heading" class="text-base font-semibold text-foreground">
						{roomEditing ? '编辑教室' : '新增教室'}
					</h2>
					<p class="mt-1 text-xs leading-5 text-muted">
						教室编号创建后不可修改，座位数必须为正整数。
					</p>
					<form
						class="mt-5 space-y-4"
						aria-label="教室表单"
						aria-busy={roomSaving}
						novalidate
						onsubmit={submitRoom}
					>
						<div>
							<label for="room-rid" class={labelClass}>教室编号</label>
							<input
								id="room-rid"
								name="rid"
								type="text"
								bind:value={roomRid}
								disabled={roomEditing !== null || roomSaving}
								autocomplete="off"
								spellcheck="false"
								placeholder="例如 C301"
								class={fieldClass}
							/>
						</div>
						<div>
							<label for="room-seats" class={labelClass}>座位数</label>
							<input
								id="room-seats"
								name="seats"
								type="number"
								min="1"
								step="1"
								inputmode="numeric"
								bind:value={roomSeats}
								disabled={roomSaving}
								placeholder="例如 60"
								class={fieldClass}
							/>
						</div>
						<div class="flex flex-wrap items-center gap-2">
							<button type="submit" disabled={roomSaving} class="{primaryButtonClass} flex-1">
								{#if roomSaving}
									<span
										class="h-4 w-4 rounded-full border-2 border-foreground/30 border-t-foreground motion-safe:animate-spin"
										aria-hidden="true"
									></span>
									正在保存…
								{:else}
									{roomEditing ? '保存修改' : '新增教室'}
								{/if}
							</button>
							{#if roomEditing}
								<button
									type="button"
									onclick={resetRoomForm}
									disabled={roomSaving}
									class={secondaryButtonClass}
								>
									取消编辑
								</button>
							{/if}
						</div>
					</form>
				</section>

				<section
					aria-labelledby="room-list-heading"
					class="min-w-0 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<div class="flex flex-wrap items-center justify-between gap-3">
						<h2 id="room-list-heading" class="text-base font-semibold text-foreground">教室列表</h2>
						<p class="text-xs text-muted">共 {rooms.length} 间教室</p>
					</div>
					{#if rooms.length === 0}
						<p
							class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
						>
							暂无教室数据。
						</p>
					{:else}
						<div class="mt-4 overflow-x-auto">
							<table class="w-full min-w-[420px] text-left text-sm">
								<caption class="sr-only">教室列表，包含编辑和删除操作</caption>
								<thead class="text-[11px] tracking-wide text-muted uppercase">
									<tr>
										<th scope="col" class="pr-4 pb-2 font-medium">教室编号</th>
										<th scope="col" class="pr-4 pb-2 font-medium">座位数</th>
										<th scope="col" class="pb-2 font-medium">操作</th>
									</tr>
								</thead>
								<tbody>
									{#each rooms as room (room.rid)}
										<tr class="border-t border-line/60">
											<td class="py-3 pr-4 font-mono text-xs text-foreground">{room.rid}</td>
											<td class="py-3 pr-4 text-foreground">{room.seats}</td>
											<td class="py-3">
												<div class="flex flex-wrap items-center gap-2">
													<button
														type="button"
														onclick={() => editRoom(room)}
														disabled={roomSaving || roomDeleting !== ''}
														class={rowActionClass}
													>
														编辑
													</button>
													<button
														type="button"
														onclick={() => void removeRoom(room)}
														disabled={roomSaving || roomDeleting !== ''}
														class={rowDeleteClass}
													>
														{roomDeleting === room.rid ? '删除中…' : '删除'}
													</button>
												</div>
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				</section>
			</div>
		{:else}
			<div
				id="panel-courses"
				role="tabpanel"
				aria-labelledby="tab-courses"
				class="mt-5 grid items-start gap-6 xl:grid-cols-[minmax(320px,380px)_minmax(0,1fr)]"
			>
				<section
					aria-labelledby="course-form-heading"
					class="rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<h2 id="course-form-heading" class="text-base font-semibold text-foreground">
						{courseEditing ? '编辑课程' : '新增课程'}
					</h2>
					<p class="mt-1 text-xs leading-5 text-muted">
						课程号创建后不可修改；学分大于 0、不超过 999.9，且最多保留一位小数。
					</p>
					<form
						class="mt-5 space-y-4"
						aria-label="课程表单"
						aria-busy={courseSaving}
						novalidate
						onsubmit={submitCourse}
					>
						<div>
							<label for="course-code" class={labelClass}>课程号</label>
							<input
								id="course-code"
								name="code"
								type="text"
								bind:value={courseCode}
								disabled={courseEditing !== null || courseSaving}
								autocomplete="off"
								spellcheck="false"
								placeholder="例如 SE"
								class={fieldClass}
							/>
						</div>
						<div>
							<label for="course-title" class={labelClass}>课程名称</label>
							<input
								id="course-title"
								name="title"
								type="text"
								bind:value={courseTitle}
								disabled={courseSaving}
								autocomplete="off"
								placeholder="例如 软件工程"
								class={fieldClass}
							/>
						</div>
						<div>
							<label for="course-credits" class={labelClass}>学分</label>
							<input
								id="course-credits"
								name="credits"
								type="number"
								min="0.1"
								max="999.9"
								step="0.1"
								inputmode="decimal"
								bind:value={courseCredits}
								disabled={courseSaving}
								placeholder="例如 3.0"
								class={fieldClass}
							/>
						</div>
						<div class="flex flex-wrap items-center gap-2">
							<button type="submit" disabled={courseSaving} class="{primaryButtonClass} flex-1">
								{#if courseSaving}
									<span
										class="h-4 w-4 rounded-full border-2 border-foreground/30 border-t-foreground motion-safe:animate-spin"
										aria-hidden="true"
									></span>
									正在保存…
								{:else}
									{courseEditing ? '保存修改' : '新增课程'}
								{/if}
							</button>
							{#if courseEditing}
								<button
									type="button"
									onclick={resetCourseForm}
									disabled={courseSaving}
									class={secondaryButtonClass}
								>
									取消编辑
								</button>
							{/if}
						</div>
					</form>
				</section>

				<section
					aria-labelledby="course-list-heading"
					class="min-w-0 rounded-3xl border border-line/70 bg-surface p-5 shadow-[var(--shadow-panel)] sm:p-6"
				>
					<div class="flex flex-wrap items-center justify-between gap-3">
						<h2 id="course-list-heading" class="text-base font-semibold text-foreground">
							课程列表
						</h2>
						<p class="text-xs text-muted">共 {courses.length} 门课程</p>
					</div>
					{#if courses.length === 0}
						<p
							class="mt-5 rounded-2xl border border-dashed border-line/70 px-5 py-8 text-center text-sm text-muted"
						>
							暂无课程数据。
						</p>
					{:else}
						<div class="mt-4 overflow-x-auto">
							<table class="w-full min-w-[520px] text-left text-sm">
								<caption class="sr-only">课程列表，包含编辑和删除操作</caption>
								<thead class="text-[11px] tracking-wide text-muted uppercase">
									<tr>
										<th scope="col" class="pr-4 pb-2 font-medium">课程号</th>
										<th scope="col" class="pr-4 pb-2 font-medium">课程名称</th>
										<th scope="col" class="pr-4 pb-2 font-medium">学分</th>
										<th scope="col" class="pb-2 font-medium">操作</th>
									</tr>
								</thead>
								<tbody>
									{#each courses as course (course.code)}
										<tr class="border-t border-line/60">
											<td class="py-3 pr-4 font-mono text-xs text-foreground">{course.code}</td>
											<td class="py-3 pr-4 text-foreground">{course.title}</td>
											<td class="py-3 pr-4 text-foreground">{course.credits}</td>
											<td class="py-3">
												<div class="flex flex-wrap items-center gap-2">
													<button
														type="button"
														onclick={() => editCourse(course)}
														disabled={courseSaving || courseDeleting !== ''}
														class={rowActionClass}
													>
														编辑
													</button>
													<button
														type="button"
														onclick={() => void removeCourse(course)}
														disabled={courseSaving || courseDeleting !== ''}
														class={rowDeleteClass}
													>
														{courseDeleting === course.code ? '删除中…' : '删除'}
													</button>
												</div>
											</td>
										</tr>
									{/each}
								</tbody>
							</table>
						</div>
					{/if}
				</section>
			</div>
		{/if}
	</StaffShell>
{:else}
	<main class="flex min-h-screen items-center justify-center bg-midnight p-6 text-muted">
		<p role="status" class="text-sm">正在跳转…</p>
	</main>
{/if}
