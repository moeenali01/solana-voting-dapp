use anchor_lang::prelude::*;

declare_id!("Gg5UofbZhB5KGNYdn68vnmMyGvXu3o6nTHsE9Gv3ZVpk");

#[program]
pub mod voting {
    use super::*;

    pub fn initializeElection(ctx: Context<InitializeElection>, name: String, description: String, regstarttime: i64, regendtime: i64, votestarttime: i64, voteendtime: i64) -> Result<()> {
        let election_state = &mut ctx.accounts.election_state;
        election_state.authority = ctx.accounts.authority.key();
        election_state.name = name;
        election_state.description = description;
        election_state.regstarttime = regstarttime;
        election_state.regendtime = regendtime;
        election_state.votestarttime = votestarttime;
        election_state.voteendtime = voteendtime;
        election_state.isregopen = false;
        election_state.isvotingactive = false;
        election_state.isfinalized = false;
        election_state.totalregisteredvoters = 0;
        election_state.totalcandidates = 0;
        election_state.totalvotescast = 0;
        Ok(())
    }


pub fn RegisterCandidate(ctx: Context<InitializeCandidate>, name: String, description: String) -> Result<()> {
    let current_time = Clock::get().unwrap().unix_timestamp;
    let election_state = &ctx.accounts.election_state;
     require!(
            current_time >= election_state.regstarttime && current_time <= election_state.regendtime,
            VotingError::RegistrationNotOpen
        );
        
        // Check if registration is explicitly enabled
        require!(
            election_state.isregopen,
            VotingError::RegistrationClosed
        );
        
        // Check if election is not finalized
        require!(
            !election_state.isfinalized,
            VotingError::ElectionFinalized
        );
    let candidate_account = &mut ctx.accounts.candidate_account;
    candidate_account.authority = ctx.accounts.authority.key();
    candidate_account.name = name;
    candidate_account.candidate_id = ctx.accounts.election_state.totalcandidates as u32;
    ctx.accounts.election_state.totalcandidates += 1;
    candidate_account.description = description;
    candidate_account.regtime = Clock::get().unwrap().unix_timestamp;
    candidate_account.vote_count = 0;
    candidate_account.isapproved = false;
    candidate_account.electionid = ctx.accounts.election_state.key();
    Ok(())
}

pub fn RegisterVoter(ctx: Context<InitializeVoter>, name: String) -> Result<()> {
    let election_state = &ctx.accounts.election_state;
        let current_time = Clock::get()?.unix_timestamp;
        
        // Check if voter registration is open
        require!(
            current_time >= election_state.regstarttime && current_time <= election_state.regendtime,
            VotingError::RegistrationNotOpen
        );
        
        // Check if registration is explicitly enabled
        require!(
            election_state.isregopen,
            VotingError::RegistrationClosed
        );
        
        // Check if election is not finalized
        require!(
            !election_state.isfinalized,
            VotingError::ElectionFinalized
        );
        
        // Check if voting hasn't started yet (voters can't register during voting)
        require!(
            current_time < election_state.votestarttime,
            VotingError::VotingAlreadyStarted
        );
    let voter_account = &mut ctx.accounts.voter_account;
    voter_account.authority =  ctx.accounts.authority.key();
    voter_account.name = name;
    voter_account.voterid = ctx.accounts.election_state.totalregisteredvoters as u32;
    ctx.accounts.election_state.totalregisteredvoters += 1;
    voter_account.regtime = Clock::get().unwrap().unix_timestamp;
    voter_account.isapproved = false;
    voter_account.hasvoted = false;
    voter_account.votedcandidateid = None;
    voter_account.electionid = ctx.accounts.election_state.key();
    voter_account.votetime = None;
    Ok(())
}

pub fn approve_candidate(ctx: Context<ApproveCandidate>) -> Result<()> {
        let election_state = &ctx.accounts.election_state;
        let candidate_account = &mut ctx.accounts.candidate_account;
        
        // Only election authority can approve candidates
        require!(
            ctx.accounts.authority.key() == election_state.authority,
            VotingError::UnauthorizedAccess
        );
        
        // Verify candidate belongs to this election
        require!(
            candidate_account.electionid == election_state.key(),
            VotingError::InvalidElection
        );
        
        // Check if election is not finalized
        require!(
            !election_state.isfinalized,
            VotingError::ElectionFinalized
        );
        
        candidate_account.isapproved = true;
        Ok(())
    }

    pub fn approve_voter(ctx: Context<ApproveVoter>) -> Result<()> {
        let election_state = &ctx.accounts.election_state;
        let voter_account = &mut ctx.accounts.voter_account;
        
        // Only election authority can approve voters
        require!(
            ctx.accounts.authority.key() == election_state.authority,
            VotingError::UnauthorizedAccess
        );
        
        // Verify voter belongs to this election
        require!(
            voter_account.electionid == election_state.key(),
            VotingError::InvalidElection
        );
        
        // Check if election is not finalized
        require!(
            !election_state.isfinalized,
            VotingError::ElectionFinalized
        );
        
        voter_account.isapproved = true;
        Ok(())
    }

    pub fn cast_vote(ctx: Context<CastVote>, candidate_id: u32) -> Result<()> {
        let election_state = &mut ctx.accounts.election_state;
        let voter_account = &mut ctx.accounts.voter_account;
        let candidate_account = &mut ctx.accounts.candidate_account;
        let current_time = Clock::get()?.unix_timestamp;
        
        // Check if voting is active
        require!(
            current_time >= election_state.votestarttime && current_time <= election_state.voteendtime,
            VotingError::VotingNotActive
        );
        
        // Check if election is not finalized
        require!(
            !election_state.isfinalized,
            VotingError::ElectionFinalized
        );
        
        // Verify voter belongs to this election
        require!(
            voter_account.electionid == election_state.key(),
            VotingError::InvalidElection
        );
        
        // Verify candidate belongs to this election
        require!(
            candidate_account.electionid == election_state.key(),
            VotingError::InvalidElection
        );
        
        // Check if voter is approved
        require!(
            voter_account.isapproved,
            VotingError::VoterNotApproved
        );
        
        // Check if voter hasn't already voted
        require!(
            !voter_account.hasvoted,
            VotingError::AlreadyVoted
        );
        
        // Cast the vote
        candidate_account.vote_count = candidate_account.vote_count.saturating_add(1);
        voter_account.hasvoted = true;
        voter_account.votedcandidateid = Some(candidate_id);
        voter_account.votetime = Some(current_time);
        election_state.totalvotescast = election_state.totalvotescast.saturating_add(1);
        
        Ok(())
    }
}

#[account]
#[derive(InitSpace)]
pub struct ElectionState{
    pub authority: Pubkey,
    #[max_len(64)]
    pub name: String,
    #[max_len(256)]
    pub description: String,
    pub regstarttime: i64,
    pub regendtime: i64,
    pub votestarttime: i64,
    pub voteendtime: i64,
    pub isregopen: bool,
    pub isvotingactive: bool,
    pub isfinalized: bool,
    pub totalregisteredvoters: u64,
    pub totalcandidates: u64,
    pub totalvotescast: u64,
}

#[account]
#[derive(InitSpace)]
pub struct CandidateAccount {
    pub authority: Pubkey,
    pub candidate_id: u32,
    #[max_len(64)]
    pub name: String,
    #[max_len(256)]
    pub description: String,
    pub regtime: i64,
    pub vote_count: u64,
    pub isapproved: bool,
    pub electionid: Pubkey,
}

#[account]
#[derive(InitSpace)]
pub struct VoterAccount {
    pub authority: Pubkey,
    pub voterid: u32,
    #[max_len(64)]
    pub name: String,
    pub regtime: i64,
    pub isapproved: bool,
    pub hasvoted: bool,
    pub votedcandidateid: Option<u32>,
    pub electionid: Pubkey,
    pub votetime: Option<i64>,
}


#[derive(Accounts)]
#[instruction(name: String)]
pub struct InitializeElection<'info> {
    #[account(init, payer = authority, space = 8 + ElectionState::INIT_SPACE,seeds=[authority.key().as_ref(), name.as_bytes()], bump)]
    pub election_state: Account<'info, ElectionState>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}



#[derive(Accounts)]
#[instruction(name: String)]
pub struct InitializeCandidate<'info> {
    
    #[account(init, payer = authority, space = 8 + CandidateAccount::INIT_SPACE, seeds = [authority.key().as_ref(), name.as_bytes()], bump)]
    pub candidate_account: Account<'info, CandidateAccount>,
    #[account(mut)]
    pub election_state: Account<'info, ElectionState>,

    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(name: String)]
pub struct InitializeVoter<'info> {
    #[account(init, payer = authority, space = 8 + VoterAccount::INIT_SPACE, seeds = [authority.key().as_ref(), name.as_bytes()], bump)]
    pub voter_account: Account<'info, VoterAccount>,
    #[account(mut)]
    pub election_state: Account<'info, ElectionState>,
    #[account(mut)]
    pub authority: Signer<'info>,
    pub system_program: Program<'info, System>,
}
#[derive(Accounts)]
pub struct ApproveCandidate<'info> {
    #[account(mut)]
    pub election_state: Account<'info, ElectionState>,
    #[account(mut)]
    pub candidate_account: Account<'info, CandidateAccount>,
    #[account(mut)]
    pub authority: Signer<'info>,
}
#[derive(Accounts)]
pub struct ApproveVoter<'info> {
    #[account(mut)]
    pub election_state: Account<'info, ElectionState>,
    #[account(mut)]
    pub voter_account: Account<'info, VoterAccount>,
    #[account(mut)]
    pub authority: Signer<'info>,
}
#[derive(Accounts)]
pub struct CastVote<'info> {
    #[account(mut)]
    pub election_state: Account<'info, ElectionState>,
    #[account(mut)]
    pub voter_account: Account<'info, VoterAccount>,
    #[account(mut)]
    pub authority: Signer<'info>,
    #[account(mut)]
    pub candidate_account: Account<'info, CandidateAccount>,
}

#[error_code]
pub enum VotingError {
    #[msg("Registration is not open at this time")]
    RegistrationNotOpen,
    #[msg("Registration has been closed")]
    RegistrationClosed,
    #[msg("Election has been finalized")]
    ElectionFinalized,
    #[msg("Voting has already started, voter registration is closed")]
    VotingAlreadyStarted,
    #[msg("Only authorized users can perform this action")]
    UnauthorizedAccess,
    #[msg("Account does not belong to this election")]
    InvalidElection,
    #[msg("Voting is not currently active")]
    VotingNotActive,
    #[msg("Voter is not approved to vote")]
    VoterNotApproved,
    #[msg("Voter has already cast their vote")]
    AlreadyVoted,
}