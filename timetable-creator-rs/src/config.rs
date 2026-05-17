pub struct HoursMap<'a, T>(&'a [&'a [T]]);

pub struct RequirementsOverwrite<'a> {
    pub allowed_hours: Option<HoursMap<'a, bool>>,
    pub allow_free_days: Option<bool>,
    pub allow_gaps: Option<bool>,
}

pub struct HygieneRulesOverwrite<'a> {
    pub gap_penalty: Option<i32>,
    pub free_day_penalty: Option<i32>,
    pub preferred_hours: Option<HoursMap<'a, i32>>,
}

pub struct Teacher<'a> {
    pub name: &'a str
}

pub struct LessonRequirement {
    pub amount: usize,
    pub lesson_index: usize,
    pub teacher_index: usize,
}

pub struct GroupConfig<'a> {
    pub name: &'a str,
    pub lessons: &'a [LessonRequirement],
    pub conflicting_groups_indexes: &'a [usize],
}

pub struct ClassroomGroup<'a> {
    pub name: &'a str,
    pub classroom_indexes: &'a [usize],
}

pub struct TimetableConfig<'a> {
    pub teachers: &'a [Teacher<'a>],
    pub classrooms_names: &'a [&'a str],
    pub classroom_groups: &'a [ClassroomGroup<'a>],

    /// Can be used to represent class as well as group that consists of a part of a class or from people that consist
    pub groups: &'a [GroupConfig<'a>],

    /// Amount of lessons per day
    pub timeslots_amount: usize,
    /// Usually `5` (each day per one week day)
    pub days: usize,

    pub default_requirements: RequirementsOverwrite<'a>,
    pub default_hygiene_rules: Option<HygieneRulesOverwrite<'a>>,
}
