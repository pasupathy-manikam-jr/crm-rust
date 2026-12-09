import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../wayfinder'
/**
* @see \App\Http\Controllers\SupportCaseController::index
* @see app/Http/Controllers/SupportCaseController.php:25
* @route '/cases'
*/
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/cases',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\SupportCaseController::index
* @see app/Http/Controllers/SupportCaseController.php:25
* @route '/cases'
*/
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\SupportCaseController::index
* @see app/Http/Controllers/SupportCaseController.php:25
* @route '/cases'
*/
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\SupportCaseController::index
* @see app/Http/Controllers/SupportCaseController.php:25
* @route '/cases'
*/
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\SupportCaseController::index
* @see app/Http/Controllers/SupportCaseController.php:25
* @route '/cases'
*/
const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\SupportCaseController::index
* @see app/Http/Controllers/SupportCaseController.php:25
* @route '/cases'
*/
indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\SupportCaseController::index
* @see app/Http/Controllers/SupportCaseController.php:25
* @route '/cases'
*/
indexForm.head = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url({
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

index.form = indexForm

/**
* @see \App\Http\Controllers\SupportCaseController::store
* @see app/Http/Controllers/SupportCaseController.php:59
* @route '/cases'
*/
export const store = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

store.definition = {
    methods: ["post"],
    url: '/cases',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\SupportCaseController::store
* @see app/Http/Controllers/SupportCaseController.php:59
* @route '/cases'
*/
store.url = (options?: RouteQueryOptions) => {
    return store.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\SupportCaseController::store
* @see app/Http/Controllers/SupportCaseController.php:59
* @route '/cases'
*/
store.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\SupportCaseController::store
* @see app/Http/Controllers/SupportCaseController.php:59
* @route '/cases'
*/
const storeForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\SupportCaseController::store
* @see app/Http/Controllers/SupportCaseController.php:59
* @route '/cases'
*/
storeForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

store.form = storeForm

/**
* @see \App\Http\Controllers\SupportCaseController::show
* @see app/Http/Controllers/SupportCaseController.php:50
* @route '/cases/{case}'
*/
export const show = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show.url(args, options),
    method: 'get',
})

show.definition = {
    methods: ["get","head"],
    url: '/cases/{case}',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\SupportCaseController::show
* @see app/Http/Controllers/SupportCaseController.php:50
* @route '/cases/{case}'
*/
show.url = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { case: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { case: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            case: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        case: typeof args.case === 'object'
        ? args.case.id
        : args.case,
    }

    return show.definition.url
            .replace('{case}', parsedArgs.case.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\SupportCaseController::show
* @see app/Http/Controllers/SupportCaseController.php:50
* @route '/cases/{case}'
*/
show.get = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: show.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\SupportCaseController::show
* @see app/Http/Controllers/SupportCaseController.php:50
* @route '/cases/{case}'
*/
show.head = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: show.url(args, options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\SupportCaseController::show
* @see app/Http/Controllers/SupportCaseController.php:50
* @route '/cases/{case}'
*/
const showForm = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\SupportCaseController::show
* @see app/Http/Controllers/SupportCaseController.php:50
* @route '/cases/{case}'
*/
showForm.get = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show.url(args, options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\SupportCaseController::show
* @see app/Http/Controllers/SupportCaseController.php:50
* @route '/cases/{case}'
*/
showForm.head = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: show.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'HEAD',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'get',
})

show.form = showForm

/**
* @see \App\Http\Controllers\SupportCaseController::update
* @see app/Http/Controllers/SupportCaseController.php:68
* @route '/cases/{case}'
*/
export const update = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

update.definition = {
    methods: ["put","patch"],
    url: '/cases/{case}',
} satisfies RouteDefinition<["put","patch"]>

/**
* @see \App\Http\Controllers\SupportCaseController::update
* @see app/Http/Controllers/SupportCaseController.php:68
* @route '/cases/{case}'
*/
update.url = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { case: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { case: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            case: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        case: typeof args.case === 'object'
        ? args.case.id
        : args.case,
    }

    return update.definition.url
            .replace('{case}', parsedArgs.case.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\SupportCaseController::update
* @see app/Http/Controllers/SupportCaseController.php:68
* @route '/cases/{case}'
*/
update.put = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

/**
* @see \App\Http\Controllers\SupportCaseController::update
* @see app/Http/Controllers/SupportCaseController.php:68
* @route '/cases/{case}'
*/
update.patch = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: update.url(args, options),
    method: 'patch',
})

/**
* @see \App\Http\Controllers\SupportCaseController::update
* @see app/Http/Controllers/SupportCaseController.php:68
* @route '/cases/{case}'
*/
const updateForm = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\SupportCaseController::update
* @see app/Http/Controllers/SupportCaseController.php:68
* @route '/cases/{case}'
*/
updateForm.put = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\SupportCaseController::update
* @see app/Http/Controllers/SupportCaseController.php:68
* @route '/cases/{case}'
*/
updateForm.patch = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PATCH',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

update.form = updateForm

/**
* @see \App\Http\Controllers\SupportCaseController::destroy
* @see app/Http/Controllers/SupportCaseController.php:89
* @route '/cases/{case}'
*/
export const destroy = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

destroy.definition = {
    methods: ["delete"],
    url: '/cases/{case}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\SupportCaseController::destroy
* @see app/Http/Controllers/SupportCaseController.php:89
* @route '/cases/{case}'
*/
destroy.url = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { case: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { case: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            case: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        case: typeof args.case === 'object'
        ? args.case.id
        : args.case,
    }

    return destroy.definition.url
            .replace('{case}', parsedArgs.case.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\SupportCaseController::destroy
* @see app/Http/Controllers/SupportCaseController.php:89
* @route '/cases/{case}'
*/
destroy.delete = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

/**
* @see \App\Http\Controllers\SupportCaseController::destroy
* @see app/Http/Controllers/SupportCaseController.php:89
* @route '/cases/{case}'
*/
const destroyForm = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\SupportCaseController::destroy
* @see app/Http/Controllers/SupportCaseController.php:89
* @route '/cases/{case}'
*/
destroyForm.delete = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

destroy.form = destroyForm

/**
* @see \App\Http\Controllers\SupportCaseController::status
* @see app/Http/Controllers/SupportCaseController.php:80
* @route '/cases/{case}/status'
*/
export const status = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: status.url(args, options),
    method: 'patch',
})

status.definition = {
    methods: ["patch"],
    url: '/cases/{case}/status',
} satisfies RouteDefinition<["patch"]>

/**
* @see \App\Http\Controllers\SupportCaseController::status
* @see app/Http/Controllers/SupportCaseController.php:80
* @route '/cases/{case}/status'
*/
status.url = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { case: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { case: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            case: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        case: typeof args.case === 'object'
        ? args.case.id
        : args.case,
    }

    return status.definition.url
            .replace('{case}', parsedArgs.case.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\SupportCaseController::status
* @see app/Http/Controllers/SupportCaseController.php:80
* @route '/cases/{case}/status'
*/
status.patch = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: status.url(args, options),
    method: 'patch',
})

/**
* @see \App\Http\Controllers\SupportCaseController::status
* @see app/Http/Controllers/SupportCaseController.php:80
* @route '/cases/{case}/status'
*/
const statusForm = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: status.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PATCH',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\SupportCaseController::status
* @see app/Http/Controllers/SupportCaseController.php:80
* @route '/cases/{case}/status'
*/
statusForm.patch = (args: { case: number | { id: number } } | [caseParam: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: status.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PATCH',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

status.form = statusForm

const cases = {
    index: Object.assign(index, index),
    store: Object.assign(store, store),
    show: Object.assign(show, show),
    update: Object.assign(update, update),
    destroy: Object.assign(destroy, destroy),
    status: Object.assign(status, status),
}

export default cases