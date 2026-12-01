package lab11

import mastercoder.Assert

/**
 * Lab11-02-MviReducer
 *
 * WHY: MVI: intent → reduce → new state (pure).
 * WORKED EXAMPLE: Loading→Success
 * HARD MODE: Wipe; rebuild blind.
 */
object Lab11_02_MviReducer {

    sealed interface State {
        data object Idle : State
        data object Loading : State
        data class Success(val data: String) : State
        data class Error(val msg: String) : State
    }
    sealed interface Intent {
        data object Load : Intent
        data class Loaded(val data: String) : Intent
        data class Failed(val msg: String) : Intent
    }
    fun reduce(state: State, intent: Intent): State = when (intent) {
        Intent.Load -> State.Loading
        is Intent.Loaded -> State.Success(intent.data)
        is Intent.Failed -> State.Error(intent.msg)
    }


    @JvmStatic
    fun main(args: Array<String>) {

        var s: State = State.Idle
        s = reduce(s, Intent.Load)
        Assert.eq(State.Loading, s)
        s = reduce(s, Intent.Loaded("ok"))
        Assert.eq(State.Success("ok"), s)

        Assert.ok("lab11_02_mvireducer")
    }
}
