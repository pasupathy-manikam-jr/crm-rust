import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../../../wayfinder'
/**
* @see \App\Http\Controllers\InboxController::index
* @see app/Http/Controllers/InboxController.php:35
* @route '/inbox'
*/
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/inbox',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\InboxController::index
* @see app/Http/Controllers/InboxController.php:35
* @route '/inbox'
*/
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\InboxController::index
* @see app/Http/Controllers/InboxController.php:35
* @route '/inbox'
*/
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\InboxController::index
* @see app/Http/Controllers/InboxController.php:35
* @route '/inbox'
*/
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\InboxController::index
* @see app/Http/Controllers/InboxController.php:35
* @route '/inbox'
*/
const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\InboxController::index
* @see app/Http/Controllers/InboxController.php:35
* @route '/inbox'
*/
indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\InboxController::index
* @see app/Http/Controllers/InboxController.php:35
* @route '/inbox'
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
* @see \App\Http\Controllers\InboxController::createLead
* @see app/Http/Controllers/InboxController.php:85
* @route '/inbox/{email}/lead'
*/
export const createLead = (args: { email: number | { id: number } } | [email: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: createLead.url(args, options),
    method: 'post',
})

createLead.definition = {
    methods: ["post"],
    url: '/inbox/{email}/lead',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\InboxController::createLead
* @see app/Http/Controllers/InboxController.php:85
* @route '/inbox/{email}/lead'
*/
createLead.url = (args: { email: number | { id: number } } | [email: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { email: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { email: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            email: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        email: typeof args.email === 'object'
        ? args.email.id
        : args.email,
    }

    return createLead.definition.url
            .replace('{email}', parsedArgs.email.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\InboxController::createLead
* @see app/Http/Controllers/InboxController.php:85
* @route '/inbox/{email}/lead'
*/
createLead.post = (args: { email: number | { id: number } } | [email: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: createLead.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\InboxController::createLead
* @see app/Http/Controllers/InboxController.php:85
* @route '/inbox/{email}/lead'
*/
const createLeadForm = (args: { email: number | { id: number } } | [email: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: createLead.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\InboxController::createLead
* @see app/Http/Controllers/InboxController.php:85
* @route '/inbox/{email}/lead'
*/
createLeadForm.post = (args: { email: number | { id: number } } | [email: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: createLead.url(args, options),
    method: 'post',
})

createLead.form = createLeadForm

/**
* @see \App\Http\Controllers\InboxController::retry
* @see app/Http/Controllers/InboxController.php:116
* @route '/inbox/{email}/retry'
*/
export const retry = (args: { email: number | { id: number } } | [email: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: retry.url(args, options),
    method: 'post',
})

retry.definition = {
    methods: ["post"],
    url: '/inbox/{email}/retry',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\InboxController::retry
* @see app/Http/Controllers/InboxController.php:116
* @route '/inbox/{email}/retry'
*/
retry.url = (args: { email: number | { id: number } } | [email: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { email: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { email: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            email: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        email: typeof args.email === 'object'
        ? args.email.id
        : args.email,
    }

    return retry.definition.url
            .replace('{email}', parsedArgs.email.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\InboxController::retry
* @see app/Http/Controllers/InboxController.php:116
* @route '/inbox/{email}/retry'
*/
retry.post = (args: { email: number | { id: number } } | [email: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: retry.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\InboxController::retry
* @see app/Http/Controllers/InboxController.php:116
* @route '/inbox/{email}/retry'
*/
const retryForm = (args: { email: number | { id: number } } | [email: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: retry.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\InboxController::retry
* @see app/Http/Controllers/InboxController.php:116
* @route '/inbox/{email}/retry'
*/
retryForm.post = (args: { email: number | { id: number } } | [email: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: retry.url(args, options),
    method: 'post',
})

retry.form = retryForm

const InboxController = { index, createLead, retry }

export default InboxController