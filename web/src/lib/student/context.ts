import { getContext, setContext } from 'svelte';
import type { Profile } from '../api/auth';

export interface StudentContext {
	user: Profile | null;
	token: string;
}

const STUDENT_CONTEXT = Symbol('student-session');

export function setStudentContext(context: StudentContext): void {
	setContext(STUDENT_CONTEXT, context);
}

export function getStudentContext(): StudentContext {
	const context = getContext<StudentContext | undefined>(STUDENT_CONTEXT);
	if (!context) {
		throw new Error('Student context is only available inside the student layout.');
	}
	return context;
}
