import { queryParams, type RouteQueryOptions, type RouteDefinition, type RouteFormDefinition, applyUrlDefaults } from './../../wayfinder'
/**
* @see \App\Http\Controllers\WebFormSubmissionController::__invoke
* @see app/Http/Controllers/WebFormSubmissionController.php:22
* @route '/f/{token}'
*/
export const submit = (args: { token: string | number } | [token: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: submit.url(args, options),
    method: 'post',
})

submit.definition = {
    methods: ["post"],
    url: '/f/{token}',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\WebFormSubmissionController::__invoke
* @see app/Http/Controllers/WebFormSubmissionController.php:22
* @route '/f/{token}'
*/
submit.url = (args: { token: string | number } | [token: string | number ] | string | number, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { token: args }
    }

    if (Array.isArray(args)) {
        args = {
            token: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        token: args.token,
    }

    return submit.definition.url
            .replace('{token}', parsedArgs.token.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\WebFormSubmissionController::__invoke
* @see app/Http/Controllers/WebFormSubmissionController.php:22
* @route '/f/{token}'
*/
submit.post = (args: { token: string | number } | [token: string | number ] | string | number, options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: submit.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebFormSubmissionController::__invoke
* @see app/Http/Controllers/WebFormSubmissionController.php:22
* @route '/f/{token}'
*/
const submitForm = (args: { token: string | number } | [token: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: submit.url(args, options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebFormSubmissionController::__invoke
* @see app/Http/Controllers/WebFormSubmissionController.php:22
* @route '/f/{token}'
*/
submitForm.post = (args: { token: string | number } | [token: string | number ] | string | number, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: submit.url(args, options),
    method: 'post',
})

submit.form = submitForm

/**
* @see \App\Http\Controllers\WebFormController::index
* @see app/Http/Controllers/WebFormController.php:21
* @route '/web-forms'
*/
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.definition = {
    methods: ["get","head"],
    url: '/web-forms',
} satisfies RouteDefinition<["get","head"]>

/**
* @see \App\Http\Controllers\WebFormController::index
* @see app/Http/Controllers/WebFormController.php:21
* @route '/web-forms'
*/
index.url = (options?: RouteQueryOptions) => {
    return index.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\WebFormController::index
* @see app/Http/Controllers/WebFormController.php:21
* @route '/web-forms'
*/
index.get = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\WebFormController::index
* @see app/Http/Controllers/WebFormController.php:21
* @route '/web-forms'
*/
index.head = (options?: RouteQueryOptions): RouteDefinition<'head'> => ({
    url: index.url(options),
    method: 'head',
})

/**
* @see \App\Http\Controllers\WebFormController::index
* @see app/Http/Controllers/WebFormController.php:21
* @route '/web-forms'
*/
const indexForm = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\WebFormController::index
* @see app/Http/Controllers/WebFormController.php:21
* @route '/web-forms'
*/
indexForm.get = (options?: RouteQueryOptions): RouteFormDefinition<'get'> => ({
    action: index.url(options),
    method: 'get',
})

/**
* @see \App\Http\Controllers\WebFormController::index
* @see app/Http/Controllers/WebFormController.php:21
* @route '/web-forms'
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
* @see \App\Http\Controllers\WebFormController::store
* @see app/Http/Controllers/WebFormController.php:30
* @route '/web-forms'
*/
export const store = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

store.definition = {
    methods: ["post"],
    url: '/web-forms',
} satisfies RouteDefinition<["post"]>

/**
* @see \App\Http\Controllers\WebFormController::store
* @see app/Http/Controllers/WebFormController.php:30
* @route '/web-forms'
*/
store.url = (options?: RouteQueryOptions) => {
    return store.definition.url + queryParams(options)
}

/**
* @see \App\Http\Controllers\WebFormController::store
* @see app/Http/Controllers/WebFormController.php:30
* @route '/web-forms'
*/
store.post = (options?: RouteQueryOptions): RouteDefinition<'post'> => ({
    url: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebFormController::store
* @see app/Http/Controllers/WebFormController.php:30
* @route '/web-forms'
*/
const storeForm = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebFormController::store
* @see app/Http/Controllers/WebFormController.php:30
* @route '/web-forms'
*/
storeForm.post = (options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: store.url(options),
    method: 'post',
})

store.form = storeForm

/**
* @see \App\Http\Controllers\WebFormController::update
* @see app/Http/Controllers/WebFormController.php:38
* @route '/web-forms/{web_form}'
*/
export const update = (args: { web_form: number | { id: number } } | [web_form: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

update.definition = {
    methods: ["put","patch"],
    url: '/web-forms/{web_form}',
} satisfies RouteDefinition<["put","patch"]>

/**
* @see \App\Http\Controllers\WebFormController::update
* @see app/Http/Controllers/WebFormController.php:38
* @route '/web-forms/{web_form}'
*/
update.url = (args: { web_form: number | { id: number } } | [web_form: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { web_form: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { web_form: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            web_form: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        web_form: typeof args.web_form === 'object'
        ? args.web_form.id
        : args.web_form,
    }

    return update.definition.url
            .replace('{web_form}', parsedArgs.web_form.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\WebFormController::update
* @see app/Http/Controllers/WebFormController.php:38
* @route '/web-forms/{web_form}'
*/
update.put = (args: { web_form: number | { id: number } } | [web_form: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'put'> => ({
    url: update.url(args, options),
    method: 'put',
})

/**
* @see \App\Http\Controllers\WebFormController::update
* @see app/Http/Controllers/WebFormController.php:38
* @route '/web-forms/{web_form}'
*/
update.patch = (args: { web_form: number | { id: number } } | [web_form: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'patch'> => ({
    url: update.url(args, options),
    method: 'patch',
})

/**
* @see \App\Http\Controllers\WebFormController::update
* @see app/Http/Controllers/WebFormController.php:38
* @route '/web-forms/{web_form}'
*/
const updateForm = (args: { web_form: number | { id: number } } | [web_form: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebFormController::update
* @see app/Http/Controllers/WebFormController.php:38
* @route '/web-forms/{web_form}'
*/
updateForm.put = (args: { web_form: number | { id: number } } | [web_form: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: update.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'PUT',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebFormController::update
* @see app/Http/Controllers/WebFormController.php:38
* @route '/web-forms/{web_form}'
*/
updateForm.patch = (args: { web_form: number | { id: number } } | [web_form: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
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
* @see \App\Http\Controllers\WebFormController::destroy
* @see app/Http/Controllers/WebFormController.php:46
* @route '/web-forms/{web_form}'
*/
export const destroy = (args: { web_form: number | { id: number } } | [web_form: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

destroy.definition = {
    methods: ["delete"],
    url: '/web-forms/{web_form}',
} satisfies RouteDefinition<["delete"]>

/**
* @see \App\Http\Controllers\WebFormController::destroy
* @see app/Http/Controllers/WebFormController.php:46
* @route '/web-forms/{web_form}'
*/
destroy.url = (args: { web_form: number | { id: number } } | [web_form: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions) => {
    if (typeof args === 'string' || typeof args === 'number') {
        args = { web_form: args }
    }

    if (typeof args === 'object' && !Array.isArray(args) && 'id' in args) {
        args = { web_form: args.id }
    }

    if (Array.isArray(args)) {
        args = {
            web_form: args[0],
        }
    }

    args = applyUrlDefaults(args)

    const parsedArgs = {
        web_form: typeof args.web_form === 'object'
        ? args.web_form.id
        : args.web_form,
    }

    return destroy.definition.url
            .replace('{web_form}', parsedArgs.web_form.toString())
            .replace(/\/+$/, '') + queryParams(options)
}

/**
* @see \App\Http\Controllers\WebFormController::destroy
* @see app/Http/Controllers/WebFormController.php:46
* @route '/web-forms/{web_form}'
*/
destroy.delete = (args: { web_form: number | { id: number } } | [web_form: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteDefinition<'delete'> => ({
    url: destroy.url(args, options),
    method: 'delete',
})

/**
* @see \App\Http\Controllers\WebFormController::destroy
* @see app/Http/Controllers/WebFormController.php:46
* @route '/web-forms/{web_form}'
*/
const destroyForm = (args: { web_form: number | { id: number } } | [web_form: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

/**
* @see \App\Http\Controllers\WebFormController::destroy
* @see app/Http/Controllers/WebFormController.php:46
* @route '/web-forms/{web_form}'
*/
destroyForm.delete = (args: { web_form: number | { id: number } } | [web_form: number | { id: number } ] | number | { id: number }, options?: RouteQueryOptions): RouteFormDefinition<'post'> => ({
    action: destroy.url(args, {
        [options?.mergeQuery ? 'mergeQuery' : 'query']: {
            _method: 'DELETE',
            ...(options?.query ?? options?.mergeQuery ?? {}),
        }
    }),
    method: 'post',
})

destroy.form = destroyForm

const webForms = {
    submit: Object.assign(submit, submit),
    index: Object.assign(index, index),
    store: Object.assign(store, store),
    update: Object.assign(update, update),
    destroy: Object.assign(destroy, destroy),
}

export default webForms